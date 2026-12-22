//! The bounds of the kept findings.

use diacraft_proof::Kind;

use super::*;

fn finding(word: &str) -> Finding {
    Finding { start: 0, end: word.len(), word: word.to_owned(), language: None, kind: Kind::Spelling, locked: false }
}

fn kept(word: &str) -> Findings {
    Arc::from(vec![finding(word)])
}

#[test]
fn what_was_used_longest_ago_goes_first() {
    let mut cache = Cache::bounded(2, 1 << 20);
    cache.put(1, kept("a"), 1);
    cache.put(2, kept("b"), 1);
    assert!(cache.get(1).is_some(), "used now, so 2 is the oldest");
    cache.put(3, kept("c"), 1);
    assert_eq!(cache.entries.len(), 2);
    assert!(cache.get(2).is_none());
    assert!(cache.get(1).is_some() && cache.get(3).is_some());
}

#[test]
fn the_bytes_are_held_and_one_that_cannot_fit_is_not_kept() {
    let mut cache = Cache::bounded(100, 300);
    cache.put(1, kept("a"), 100);
    cache.put(2, kept("b"), 100);
    assert_eq!(cache.entries.len(), 1, "two of 197 bytes are more than 300");
    assert!(cache.get(2).is_some());
    cache.put(3, kept("c"), 1_000);
    assert!(cache.get(3).is_none() && cache.get(2).is_some());
    cache.put(2, kept("b"), 1);
    assert!(cache.bytes < 100, "a key put again is counted once: {}", cache.bytes);
    cache.clear();
    assert_eq!((cache.entries.len(), cache.bytes), (0, 0));
}

#[test]
fn a_change_of_anything_a_check_reads_changes_the_key() {
    let cache = Cache::default();
    let spans = [Span { range: 0..3, language: Effective::None }];
    let key = cache.key("abc", &spans, &Options::default(), [0, 0, 0]);
    assert_eq!(key, cache.key("abc", &spans, &Options::default(), [0, 0, 0]));
    assert_ne!(key, cache.key("abd", &spans, &Options::default(), [0, 0, 0]));
    assert_ne!(key, cache.key("abc", &spans, &Options::default(), [0, 0, 1]));
    assert_ne!(key, cache.key("abc", &spans, &Options { flag_repeated: false, ..Options::default() }, [0, 0, 0]));
    assert_ne!(key, cache.key("abc", &[], &Options::default(), [0, 0, 0]));
}
