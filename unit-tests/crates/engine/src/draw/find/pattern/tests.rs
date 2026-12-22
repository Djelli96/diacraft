use super::*;

fn all(what: &str, hay: &str, case: bool, whole: bool) -> Vec<(usize, usize)> {
    let pattern = Pattern::parse(what, case, whole).unwrap();
    let mut out = Vec::new();
    pattern
        .find_in(hay, 0, &mut Work::new(u64::MAX), |s, e| {
            out.push((s, e));
            true
        })
        .unwrap();
    out
}

/// The reference: a match at every position that has the characters, then the non-overlap and whole-word rules, on a `Vec<char>`.
fn reference(what: &str, hay: &str, case: bool, whole: bool) -> Vec<(usize, usize)> {
    let pattern = Pattern::parse(what, case, whole).unwrap();
    let text: Vec<char> = hay.chars().collect();
    let m = pattern.toks.len();
    let mut out = Vec::new();
    let mut i = 0;
    while i + m <= text.len() {
        let here = (0..m).all(|k| pattern.tok_matches(pattern.toks[k], text[i + k]));
        let prev = i.checked_sub(1).map(|j| text[j]);
        let next = text.get(i + m).copied();
        if here && (!whole || (!prev.is_some_and(is_word) && !next.is_some_and(is_word))) {
            out.push((i, i + m));
            i += m;
        } else {
            i += 1;
        }
    }
    out
}

#[test]
fn plain_text_is_found_every_time_and_matches_do_not_overlap() {
    assert_eq!(all("ab", "ab ab xab", true, false), vec![(0, 2), (3, 5), (7, 9)]);
    assert_eq!(all("aa", "aaaaa", true, false), vec![(0, 2), (2, 4)], "the search goes on after a match");
}

#[test]
fn match_case_compares_the_characters_as_they_are() {
    assert_eq!(all("cat", "Cat cat CAT", false, false), vec![(0, 3), (4, 7), (8, 11)]);
    assert_eq!(all("cat", "Cat cat CAT", true, false), vec![(4, 7)]);
    assert_eq!(all("É", "é É", false, false), vec![(0, 1), (2, 3)], "a letter with an accent folds too");
}

/// V6 of the Home tab specification: with Find whole words only, "for" is found in "for forest" once.
#[test]
fn whole_words_only_finds_for_in_for_and_not_in_forest() {
    assert_eq!(all("for", "for forest", false, true), vec![(0, 3)]);
    assert_eq!(all("for", "for forest", false, false), vec![(0, 3), (4, 7)]);
    assert_eq!(all("for", "a_for for_b (for)", false, true), vec![(13, 16)], "an underscore and a digit are word characters, a bracket is not");
    assert_eq!(all("for", "4for for4 for", false, true), vec![(10, 13)]);
}

#[test]
fn the_special_characters_are_the_ones_the_dialog_lists() {
    assert_eq!(all("a^tb", "a\tb ab", true, false), vec![(0, 3)], "a tab");
    assert_eq!(all("a^lb", "a\u{2028}b a\nb", true, false), vec![(0, 3)], "a manual line break is not a paragraph end");
    assert_eq!(all("co^-op", "co\u{ad}op coop", true, false), vec![(0, 5)], "an optional hyphen");
    assert_eq!(all("c^?t", "cat cut ct c\nt", true, false), vec![(0, 3), (4, 7), (11, 14)], "any one character, a line end too");
    assert_eq!(all("2^^3", "2^3 23", true, false), vec![(0, 3)], "a caret");
    assert_eq!(all("a^x", "a^x ax", true, false), vec![(0, 3)], "a caret before another letter is a caret");
    assert_eq!(all("a^", "a^", true, false), vec![(0, 2)], "and a caret at the end");
}

#[test]
fn the_wildcard_and_case_folding_take_the_general_path_and_agree_with_the_reference() {
    let hays = ["", "x", "Hello hello HELLO", "aaaa aab aaab", "ünï çödé ÜNÏ", "a\tb\u{2028}c", "🙂a🙂a🙂", "for forest For_each (for)"];
    let whats = ["a", "aa", "aab", "h^?llo", "^?", "ü", "ï ç", "🙂a", "for", "^t", "b^lc", "^^"];
    for hay in hays {
        for what in whats {
            for case in [true, false] {
                for whole in [true, false] {
                    assert_eq!(all(what, hay, case, whole), reference(what, hay, case, whole), "{what:?} in {hay:?}, case {case}, whole {whole}");
                }
            }
        }
    }
}

#[test]
fn a_search_can_start_part_way_and_counts_characters_not_bytes() {
    let pattern = Pattern::parse("é", true, false).unwrap();
    let hay = "éaéaé";
    for (from, want) in
        [(0, vec![(0, 1), (2, 3), (4, 5)]), (1, vec![(2, 3), (4, 5)]), (2, vec![(2, 3), (4, 5)]), (3, vec![(4, 5)]), (5, vec![]), (9, vec![])]
    {
        let mut got = Vec::new();
        pattern
            .find_in(hay, from, &mut Work::new(u64::MAX), |s, e| {
                got.push((s, e));
                true
            })
            .unwrap();
        assert_eq!(got, want, "from {from}");
    }
    // From part-way, the character before the start is the one a whole-word check looks at.
    let word = Pattern::parse("for", true, true).unwrap();
    let mut got = Vec::new();
    word.find_in("xfor for", 1, &mut Work::new(u64::MAX), |s, e| {
        got.push((s, e));
        true
    })
    .unwrap();
    assert_eq!(got, vec![(5, 8)], "the f at 1 follows an x, so it is not a whole word");
}

#[test]
fn the_search_stops_when_the_caller_says_so() {
    let pattern = Pattern::parse("a", true, false).unwrap();
    let mut seen = 0;
    pattern
        .find_in("aaaaaaaa", 0, &mut Work::new(u64::MAX), |_, _| {
            seen += 1;
            seen < 3
        })
        .unwrap();
    assert_eq!(seen, 3);
}

#[test]
fn an_empty_or_too_long_pattern_is_refused_in_words() {
    assert_eq!(Pattern::parse("", true, false).unwrap_err(), "`what` must hold something to find");
    let long = "a".repeat(MAX_PATTERN_CHARS + 1);
    assert_eq!(Pattern::parse(&long, true, false).unwrap_err(), format!("`what` must be at most {MAX_PATTERN_CHARS} characters"));
    assert_eq!(Pattern::parse(&"a".repeat(MAX_PATTERN_CHARS), true, false).unwrap().len(), MAX_PATTERN_CHARS);
}

/// Counted, not timed: the worst text for the plain loop (the pattern's first character over and over, then a miss) is charged for what it costs, so the budget
/// stops it, and the cost is the text's length times the pattern's at most.
#[test]
fn a_hostile_pattern_and_text_are_charged_for_the_work_and_stopped_by_the_budget() {
    let hay = "a".repeat(100_000);
    let pattern = Pattern::parse(&format!("{}b", "a".repeat(999)), false, false).unwrap();
    let mut work = Work::new(10_000_000);
    let out = pattern.find_in(&hay, 0, &mut work, |_, _| true);
    assert_eq!(out, Err(Refused), "100,000 x 1,000 comparisons pass ten million steps");
    assert!(work.used() > 10_000_000 && work.used() < 10_000_000 + 2_000, "the charge stops where the limit is passed: {}", work.used());
    // The same text with a short pattern costs a few steps for each character.
    let mut work = Work::new(u64::MAX);
    Pattern::parse("ab", false, false).unwrap().find_in(&hay, 0, &mut work, |_, _| true).unwrap();
    assert!(work.used() <= 3 * 100_000, "{}", work.used());
}

/// The plain case is linear: `str::find` goes through ten megabytes charging about a step for each byte, and finds every match.
#[test]
fn the_plain_case_is_charged_by_bytes_and_finds_every_match_in_ten_megabytes() {
    let hay = format!("{}needle", "x".repeat(10 * 1024 * 1024));
    let pattern = Pattern::parse("needle", true, false).unwrap();
    let mut work = Work::new(u64::MAX);
    let mut got = Vec::new();
    pattern
        .find_in(&hay, 0, &mut work, |s, e| {
            got.push((s, e));
            true
        })
        .unwrap();
    assert_eq!(got, vec![(10 * 1024 * 1024, 10 * 1024 * 1024 + 6)]);
    assert!(work.used() <= 10 * 1024 * 1024 + 64, "about a step for each byte: {}", work.used());
}
