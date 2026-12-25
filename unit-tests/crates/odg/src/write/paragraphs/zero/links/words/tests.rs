use super::*;

/// Where the words of the links at `at` in `old` are in `new`, the whole texts looked through.
fn found(old: &str, new: &str, at: &[(usize, usize)]) -> (Vec<Option<usize>>, u64) {
    let wanted: Vec<Wanted> = at.iter().map(|&(from, to)| Wanted { from, to }).collect();
    let mut steps = 0;
    let places = find_words((old, (0, old.chars().count())), (new, (0, new.chars().count())), &wanted, &mut steps).unwrap();
    (places, steps)
}

#[test]
fn links_of_several_lengths_are_each_found_by_their_words() {
    let (places, _) = found("one two three four", "four three two one", &[(0, 3), (4, 7), (8, 13), (14, 18)]);
    assert_eq!(places, [Some(15), Some(11), Some(5), Some(0)]);
    // Words that are not there, and words that are there another number of times.
    assert_eq!(found("one two", "two two", &[(0, 3), (4, 7)]).0, [None, None]);
    // Letters of more than a byte are counted as characters.
    assert_eq!(found("é là, é", "où là, é", &[(2, 4), (6, 7)]).0, [Some(3), None]);
}

/// Only the stretches are looked through, and the characters beside them tell whether a word is whole.
#[test]
fn a_stretch_knows_what_stands_beside_it() {
    let look = |new: (usize, usize)| find_words(("x go y", (2, 4)), ("ago go goes", new), &[Wanted { from: 2, to: 4 }], &mut 0).unwrap();
    assert_eq!(look((4, 6)), [Some(4)]);
    assert_eq!(look((1, 3)), [None], "the end of `ago`");
    assert_eq!(look((7, 9)), [None], "the start of `goes`");
    assert_eq!(look((0, 11)), [Some(4)], "the one that is a word");
    assert_eq!(look((5, 5)), [None]);
    let stretch = Stretch::of("abcd", (1, 3));
    assert_eq!((stretch.text, stretch.before, stretch.after), ("bc", Some('a'), Some('d')));
    let past = Stretch::of("ab", (1, 9));
    assert_eq!((past.text, past.before, past.after), ("b", Some('a'), None));
}

/// The hash that moves on is the hash of the window made anew, whatever its length.
#[test]
fn the_hash_of_each_window_is_that_of_its_characters() {
    let text = "añb 漢字ab añb";
    let whole = Stretch::of(text, (0, text.chars().count()));
    for length in 1..=text.chars().count() {
        let mut windows = 0;
        whole.windows(length, |window| {
            assert_eq!(window.words.chars().count(), length);
            assert_eq!(window.hash, window.words.chars().fold(0, pushed), "{length}: {}", window.words);
            assert_eq!(window.words, text.chars().skip(window.at).take(length).collect::<String>());
            windows += 1;
        });
        assert_eq!(windows, text.chars().count() - length + 1);
    }
    whole.windows(99, |_| panic!("no window is longer than the text"));
}

/// Many links cost a walk for each length and not for each link, and the lengths are held to a number: the shortest are looked for.
#[test]
fn the_steps_are_the_walks_and_the_walks_are_held_to_a_number() {
    let text = "a ".repeat(1_000);
    let at: Vec<(usize, usize)> = (0..1_000).map(|k| (2 * k, 2 * k + 1)).collect();
    let (places, steps) = found(&text, &text, &at);
    assert!(places.iter().zip(&at).all(|(place, (from, _))| *place == Some(*from)));
    assert_eq!(steps, 6_000, "one walk of the new text and two of the old");
    let words: Vec<String> = (1..=80).map(|n| "w".repeat(n)).collect();
    let text = words.join(" ");
    let mut from = 0;
    let at: Vec<(usize, usize)> = words
        .iter()
        .map(|w| {
            let one = (from, from + w.len());
            from += w.len() + 1;
            one
        })
        .collect();
    let (places, steps) = found(&text, &text, &at);
    assert_eq!(places.iter().filter(|place| place.is_some()).count(), MOST_LENGTHS);
    assert!(places[MOST_LENGTHS - 1].is_some() && places[MOST_LENGTHS].is_none());
    assert_eq!(steps, (3 * text.len() * MOST_LENGTHS) as u64);
}
