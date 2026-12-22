use serde_json::json;

use super::*;

fn draft(tags: &[&str]) -> EditingDraft {
    let now: Vec<String> = tags.iter().map(|t| (*t).to_owned()).collect();
    EditingDraft {
        start: now.clone(),
        now,
        marked: 0,
        filter: String::new(),
        known: Vec::new(),
        states: Vec::new(),
        can_add_dictionary: false,
        pick: false,
    }
}

fn names(d: &EditingDraft) -> Vec<&str> {
    d.now.iter().map(String::as_str).collect()
}

#[test]
fn add_remove_and_prefer_keep_the_list_whole_and_say_what_changed() {
    let mut d = draft(&["en-US"]);
    assert_eq!(d.change(), None, "nothing changed");
    d.remove();
    assert_eq!(names(&d), ["en-US"], "the last language stays");
    d.add("fr-FR".to_owned());
    d.add("fr-FR".to_owned());
    d.add("de-DE".to_owned());
    assert_eq!(names(&d), ["en-US", "fr-FR", "de-DE"], "each once");
    assert_eq!(d.marked, 2, "the added one is marked");
    d.prefer();
    assert_eq!((names(&d), d.marked), (vec!["de-DE", "en-US", "fr-FR"], 0));
    d.prefer();
    assert_eq!(names(&d), ["de-DE", "en-US", "fr-FR"], "the preferred one stays");
    d.marked = 2;
    d.remove();
    assert_eq!((names(&d), d.marked), (vec!["de-DE", "en-US"], 1), "the mark moves to the row left");
    assert_eq!(d.change(), Some(("language.editing", json!({"languages": ["de-DE", "en-US"]}))));
}

#[test]
fn no_more_languages_than_a_person_keeps() {
    let mut d = draft(&["en-US"]);
    for n in 0..MAX_EDITING_LANGUAGES + 5 {
        d.add(format!("x-{n}"));
    }
    assert_eq!(d.now.len(), MAX_EDITING_LANGUAGES);
}

/// An answer's states are kept by tag, and a language with no state keeps none.
#[test]
fn states_are_read_from_the_answer_when_it_holds_them() {
    let states = states_of(&json!({"languages": [{"tag": "en-US", "proofing": "missing"}, {"tag": "fr-FR"}]}));
    assert_eq!(states.len(), 1);
    assert!(states.first().is_some_and(|s| s.tag == "en-US" && s.missing && s.words == "Proofing not installed"));
    assert!(states_of(&json!({"languages": []})).is_empty());
}
