use diacraft_doc::RawAttrs;

use super::*;

fn mark(attrs: &[(&str, &str)]) -> RawNode {
    RawNode::Element(RawElement { name: Arc::from("text:bookmark"), attrs: RawAttrs::from_pairs(attrs.iter().copied()), children: Vec::new() })
}

#[test]
fn a_mark_is_held_whatever_namespaces_it_declares() {
    let (bare, declared) = (mark(&[("text:name", "here")]), mark(&[("text:name", "here"), ("xmlns:text", "urn:x")]));
    assert!(is_held(&bare, &declared, false) && is_held(&declared, &bare, false));
    assert!(!is_held(&mark(&[("text:name", "there")]), &bare, true), "another mark is none");
}

#[test]
fn the_name_of_a_mark_is_asked_for_but_in_a_shape_that_is_new_to_the_file() {
    let (named, bare) = (mark(&[("text:name", "here"), ("xml:id", "m1")]), mark(&[("text:name", "here")]));
    assert!(is_held(&bare, &named, true));
    assert!(!is_held(&bare, &named, false), "the mark of a shape of the file keeps its name");
    assert!(!is_held(&RawNode::Text(Arc::from("here")), &named, true));
}
