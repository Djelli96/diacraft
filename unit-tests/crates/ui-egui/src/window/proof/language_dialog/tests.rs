use serde_json::json;

use super::*;

fn listed() -> Vec<Entry> {
    entries(&json!({"languages": [
        {"tag": "fr-FR", "name": "French (France)", "editing": true, "proofing": "ready", "source": "built-in"},
        {"tag": "de-DE", "name": "German (Germany)", "editing": false},
        {"tag": "gsw-CH", "name": "Swiss German (Switzerland)", "editing": false},
        {"name": "no tag"},
        {"tag": "xx"},
    ]}))
}

#[test]
fn an_answer_gives_the_entries_with_their_names_and_states_and_leaves_out_the_broken() {
    let entries = listed();
    let tags: Vec<&str> = entries.iter().map(|e| e.tag.as_str()).collect();
    assert_eq!(tags, ["fr-FR", "de-DE", "gsw-CH"]);
    assert_eq!(entries.first().and_then(|e| e.state), Some("Proofing ready: built in"));
    assert_eq!(entries.get(1).and_then(|e| e.state), None);
}

#[test]
fn a_filter_keeps_names_and_tags_that_hold_its_words_and_the_line_parts_the_editing_ones() {
    let all = listed();
    let shown = kept(&all, "");
    assert_eq!(shown.len(), 3);
    assert_eq!(line_at(&shown, false), Some(1), "after the editing language");
    let german = kept(&all, " GERMAN ");
    assert_eq!(german.len(), 2);
    assert_eq!(line_at(&german, true), None, "no line while a filter narrows the list");
    assert_eq!(kept(&all, "gsw").len(), 1);
    assert!(kept(&all, "zulu").is_empty());
}

#[test]
fn mixed_and_no_language_mark_nothing() {
    assert_eq!(marked(&json!({"language": "de-DE", "no_proofing": false})), (Some("de-DE".to_owned()), Some(false)));
    assert_eq!(marked(&json!({"language": "mixed", "no_proofing": "mixed"})), (None, None));
    assert_eq!(marked(&json!({"language": "x-none", "no_proofing": true})), (None, Some(true)));
    assert_eq!(marked(&Value::Null), (None, None));
}
