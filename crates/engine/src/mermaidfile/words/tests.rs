use diacraft_mermaid::notes::class;

use super::{opened, sentence};
use crate::import::Note;

fn note(class: &str, count: u64, cases: &[&str]) -> Note {
    Note { class: class.to_owned(), count, cases: cases.iter().map(|case| (*case).to_owned()).collect(), libraries: Vec::new() }
}

#[test]
fn every_class_has_a_sentence_for_one_and_for_more() {
    for class in class::ALL {
        for count in [1, 3] {
            let said = sentence(&note(class, count, &["a", "b"])).unwrap_or_else(|| panic!("{class} has no words"));
            assert!(said.ends_with('.') && !said.contains("mermaid_") && !said.contains("{"), "{said}");
            assert!(class == class::LAYOUT_REFUSED || said.starts_with(&count.to_string()), "{said}");
        }
    }
    assert_eq!(sentence(&note("dot_label_cut", 1, &[])), None);
}

#[test]
fn a_sentence_counts_and_names() {
    assert_eq!(sentence(&note(class::CLICK_IGNORED, 1, &["A"])).unwrap(), "1 click action is left out (A).");
    assert_eq!(sentence(&note(class::SUBGRAPHS_UNFRAMED, 2, &["one", "two"])).unwrap(), "2 subgraphs are drawn without their frames (one, two).");
    let refused = "The flowchart is not laid out, and its shapes stand in rows";
    assert_eq!(sentence(&note(class::LAYOUT_REFUSED, 1, &["it is too large."])).unwrap(), format!("{refused}: it is too large."));
    assert_eq!(sentence(&note(class::LAYOUT_REFUSED, 1, &[])).unwrap(), format!("{refused}."));
}

#[test]
fn the_card_says_that_no_save_writes_the_file() {
    assert!(opened("flow.MMD").unwrap().contains("flow.MMD stays as it is"));
    assert_eq!(opened("flow.dot"), None);
}
