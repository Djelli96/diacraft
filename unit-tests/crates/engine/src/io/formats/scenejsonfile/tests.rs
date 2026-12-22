use super::*;
use crate::nativefile::open::READ_BUDGET;

fn error(kind: ErrorKind, class: &'static str, words: &str) -> ImportError {
    ImportError { kind, class, words: words.to_owned() }
}

#[test]
fn a_not_a_scene_refusal_ends_with_its_class() {
    let e = error(ErrorKind::NotMine, "scenejson_not_a_scene", "the JSON is not a supported scene envelope");
    let words = refused(&e, &HeldMemory::default(), 0);
    assert_eq!(words, "the JSON is not a supported scene envelope (scenejson_not_a_scene)");
    assert!(words.ends_with("(scenejson_not_a_scene)"), "{words}");
}

#[test]
fn a_damaged_scene_refusal_gives_the_reader_words_first_and_the_class_in_brackets() {
    let e = error(ErrorKind::Malformed, "scenejson_malformed", "the scene JSON is damaged or has conflicting fields");
    assert_eq!(
        refused(&e, &HeldMemory::default(), 0),
        "this file is damaged (scenejson_malformed): the scene JSON is damaged or has conflicting fields"
    );
}

#[test]
fn a_scene_refused_for_memory_beside_what_is_held_says_what_is_held_or_to_wait() {
    let e = error(ErrorKind::OutOfMemory, "scenejson_out_of_memory", "the scene exceeds the live memory limit");
    let held = HeldMemory { drawing: 700, stencils: 30, process: 900 };
    assert_eq!(
        refused(&e, &held, 0),
        format!(
            "not enough memory beside what is open (scenejson_out_of_memory): the scene exceeds the live memory limit: {}",
            held.words_of(READ_BUDGET)
        )
    );
    assert_eq!(
        refused(&e, &held, 1234),
        format!(
            "not enough memory beside what is open (scenejson_out_of_memory): the scene exceeds the live memory limit: another file is being read, and holds 1234 of the {READ_BUDGET} bytes that reading a file may use at once until it has been read: wait for it to finish, and open this file again"
        )
    );
    assert_eq!(
        refused(&e, &HeldMemory::default(), 0),
        "this file is too big to open safely (scenejson_out_of_memory): the scene exceeds the live memory limit"
    );
}
