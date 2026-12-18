//! The work of the second reading of a name (`bare.rs`) stays about the length of the text: a run of the characters R69 lists is scanned once, whatever it holds.

use super::*;

/// The bytes the scans looked at when `source` is read the second way, and whether it parsed.
fn looked_at(source: &str) -> (usize, bool) {
    let mut parser = Parser::new(source, MAX_NODES, None, true);
    let parsed = parser.formula().is_ok();
    (parser.looked, parsed)
}

#[test]
fn a_long_run_of_words_with_no_bang_after_it_is_scanned_once() {
    let words = "ab ".repeat(100_000);
    let (looked, _) = looked_at(&words);
    assert!(looked <= words.len() + 8, "looked at {looked} bytes of {}", words.len());
}

#[test]
fn every_name_inside_a_run_that_was_scanned_reuses_the_scan() {
    // 400 names joined by the word operator `GT`: each begins inside the run of the first, which has no bang after it. Scanned for each, that is 400 times the text.
    let chain = vec!["x"; 400].join(" GT ");
    let (looked, parsed) = looked_at(&chain);
    assert!(parsed, "the chain parses as comparisons");
    assert!(looked <= chain.len() + 8, "looked at {looked} bytes of {}", chain.len());
}

#[test]
fn many_names_each_with_a_bang_are_scanned_once_each() {
    let text = "a b!X + ".repeat(200) + "1";
    let (looked, parsed) = looked_at(&text);
    assert!(parsed);
    // Each name is scanned once and each name taken is cut once: the names are apart, so the cuts are no more than the text.
    assert!(looked <= 2 * text.len() + 8, "looked at {looked} bytes of {}", text.len());
}

#[test]
fn a_run_followed_by_a_bang_is_taken_from_the_scan_that_found_it() {
    let source = "Big disc.8!Width";
    let mut parser = Parser::new(source, MAX_NODES, None, true);
    let first = parser.bare_run();
    let looked = parser.looked;
    let again = parser.bare_run();
    assert_eq!(first.map(|r| (r.start, r.end)), again.map(|r| (r.start, r.end)));
    assert_eq!(parser.looked, looked, "the second look scans nothing");
    assert_eq!(first.map(|r| r.end), Some("Big disc.8".len()));
}

#[test]
fn the_first_reading_looks_at_no_run() {
    let mut parser = Parser::new("Big disc.8!Width", MAX_NODES, None, false);
    assert!(parser.bare_run().is_none());
    assert_eq!(parser.looked, 0);
}

/// 511 names that begin inside one run, as many as one formula may hold, and then the tail that run ends with before its `!`.
fn names_in_one_run_ending_with(tail: &str) -> String {
    format!("{}{tail}!W", "x GT ".repeat(511))
}

/// The bytes looked at stay about the length of the text (a small factor) and the text does not parse as a formula.
fn assert_looked_at_the_length_of(text: &str) {
    let (looked, parsed) = looked_at(text);
    assert!(!parsed, "the text is no formula");
    assert!(looked <= 2 * text.len() + 8, "looked at {looked} bytes of {}", text.len());
}

#[test]
fn a_run_with_an_empty_part_is_refused_from_its_scan_for_every_name_that_begins_in_it() {
    // `1.1.1. ... .1..1`: two points together leave an empty part, so no name that begins before it can be taken, and each of the 511 does not cut the rest to find that out.
    assert_looked_at_the_length_of(&names_in_one_run_ending_with(&format!("{}.1", "1.".repeat(20_000))));
}

#[test]
fn a_run_with_a_part_over_the_name_limit_is_refused_from_its_scan_for_every_name_that_begins_in_it() {
    assert_looked_at_the_length_of(&names_in_one_run_ending_with(&format!("{}{}", "1.".repeat(20_000), "1".repeat(MAX_NAME_BYTES + 1))));
}

#[test]
fn a_run_with_a_point_right_before_its_bang_is_refused_from_its_scan_for_every_name_that_begins_in_it() {
    assert_looked_at_the_length_of(&names_in_one_run_ending_with(&"1.".repeat(20_000)));
}

/// The segments of the name at `at`, read by hand as a name always was: the run up to the `!` without the blanks before it, cut at its points, none of the parts empty or too long.
fn cut_by_hand(source: &str, at: usize) -> Option<Vec<String>> {
    let bang = source.find('!')?;
    let text = source.get(at..bang)?.trim_end_matches(' ');
    let parts: Vec<&str> = text.split('.').collect();
    if parts.iter().any(|part| part.is_empty() || part.len() > MAX_NAME_BYTES) {
        return None;
    }
    Some(parts.into_iter().map(str::to_owned).collect())
}

fn names_read_at(parser: &mut Parser<'_>, at: usize) -> Option<Vec<String>> {
    parser.pos = at;
    let segments = parser.bare_segments().ok().flatten()?;
    Some(segments.iter().map(|segment| segment.name.to_string()).collect())
}

#[test]
fn a_name_that_begins_inside_a_run_is_taken_or_refused_as_cutting_it_would_say() {
    let long = "a".repeat(MAX_NAME_BYTES + 76);
    let sources = [
        "ab.cd..e f!X".to_owned(),
        "ab.cd.!X".to_owned(),
        "ab.cd.  !X".to_owned(),
        "a. !X".to_owned(),
        "ab cd  !X".to_owned(),
        format!("{long}.b c!X"),
        format!("ab.{}.d e!X", "c".repeat(MAX_NAME_BYTES + 6)),
        format!("ab.cd.{long}!X"),
        format!("ab..{}.d e!X", "c".repeat(MAX_NAME_BYTES + 6)),
    ];
    for source in &sources {
        let mut shared = Parser::new(source, usize::MAX, None, true);
        for (at, c) in source.char_indices().filter(|(_, c)| bare::begins_bare(*c)) {
            let mut alone = Parser::new(source, usize::MAX, None, true);
            let by_hand = cut_by_hand(source, at);
            assert_eq!(names_read_at(&mut alone, at), by_hand, "{c} at {at} of a source {} bytes long, read alone", source.len());
            assert_eq!(names_read_at(&mut shared, at), by_hand, "{c} at {at} of a source {} bytes long, after the names before it", source.len());
        }
    }
}

#[test]
fn each_part_of_a_name_that_is_taken_counts_as_a_node_and_the_name_is_cut_once() {
    let source = "Big disc.v2.8!Width";
    let mut parser = Parser::new(source, MAX_NODES, None, true);
    let taken = parser.bare_segments().ok().flatten();
    assert_eq!(taken.map(|segments| segments.len()), Some(3));
    assert_eq!(parser.nodes, 3);
    let name = "Big disc.v2.8".len();
    assert_eq!(parser.looked, 2 * name + 1, "one scan of the run and one cut of the name");
    let mut whole = Parser::new(source, MAX_NODES, None, true);
    assert!(whole.formula().is_ok());
    assert!(whole.looked <= 2 * source.len(), "looked at {} bytes of {}", whole.looked, source.len());
}

#[test]
fn a_name_that_would_use_up_the_nodes_is_refused_as_it_has_been() {
    let mut parser = Parser::new("a.b.c!X", 2, None, true);
    assert!(parser.bare_segments().is_err());
}
