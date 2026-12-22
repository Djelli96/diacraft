use super::*;

fn note(class: &str, count: u64, cases: &[&str]) -> Note {
    Note { class: class.to_owned(), count, cases: cases.iter().map(|case| (*case).to_owned()).collect(), libraries: Vec::new() }
}

#[test]
fn every_class_the_reader_counts_has_a_sentence_for_one_and_for_more() {
    for class in class::ALL {
        for count in [1, 2] {
            let said = sentence(&note(class, count, &["a", "b"])).unwrap_or_else(|| panic!("{class} has no sentence"));
            assert!(said.ends_with('.') && !said.ends_with(".."), "{said}");
            assert!(said.split_whitespace().count() <= 32, "{said}");
            assert!(!said.contains("bpmn_") && !said.contains('{'), "{said}");
        }
    }
    assert_eq!(sentence(&note("dot_graph_ignored", 1, &[])), None);
}

#[test]
fn a_sentence_counts_and_names_its_cases() {
    let said = |class, count, cases: &[&str]| sentence(&note(class, count, cases)).unwrap();
    assert_eq!(said(class::SUBPROCESS_CONTENT_HIDDEN, 2, &["a", "b"]), "2 sub-processes are drawn closed, without the steps inside (a, b).");
    assert_eq!(said(class::ID_REPEATED, 1, &["t"]), "1 id is held by more than one element: what refers to it goes to the first (t).");
    assert_eq!(said(class::LAYOUT_REFUSED, 1, &["too many."]), "A part of the model is not laid out, and its shapes stand in rows: too many.");
}

#[test]
fn the_units_of_the_diagrams_are_said() {
    let said = |count, cases: &[&str]| sentence(&note(class::UNITS_USED, count, cases)).unwrap();
    assert_eq!(said(1, &["72: resolution"]), "The diagram was read with 72 units to an inch, as the file says.");
    assert_eq!(said(1, &["96: no resolution"]), "The diagram was read with 96 units to an inch, the usual number.");
    assert_eq!(
        said(3, &["72: resolution", "96: resolution not usable"]),
        "3 diagrams were read with 72 units to an inch, as the file says, or 96 units to an inch, since the file's own number could not be used."
    );
}

/// The command line tells the classes and their counts without the cases.
#[test]
fn every_sentence_is_whole_without_its_cases() {
    for class in class::ALL {
        let said = sentence(&note(class, 1, &[])).unwrap();
        assert!(said.ends_with('.') && !said.contains(" .") && !said.contains(":."), "{said}");
    }
    assert_eq!(sentence(&note(class::LAYOUT_REFUSED, 1, &[])).unwrap(), "A part of the model is not laid out, and its shapes stand in rows.");
}

#[test]
fn the_card_says_the_file_stays_as_it_is() {
    assert_eq!(opened("a.bpmn").unwrap(), "a.bpmn was opened as a new drawing. Save asks for a new file, and a.bpmn stays as it is.");
    assert_eq!(opened("a.gv"), None);
}
