//! The text inside an element.

use diacraft_container::xml::{El, Node};

/// The text of `el` itself, its runs joined, at most `most` bytes of it. → the text and whether it was cut.
pub(crate) fn joined(el: &El, most: usize) -> (String, bool) {
    let mut text = String::new();
    for run in el.children.iter().filter_map(run) {
        let (part, cut) = head(run, most - text.len());
        text.push_str(part);
        if cut {
            return (text, true);
        }
    }
    (text, false)
}

/// The text of `node` when it is a run of text.
pub(crate) fn run(node: &Node) -> Option<&str> {
    match node {
        Node::Text(text) | Node::CData(text) => Some(text),
        _ => None,
    }
}

/// The start of `text` that is at most `most` bytes of whole characters, and whether that is less than all of it.
fn head(text: &str, most: usize) -> (&str, bool) {
    if text.len() <= most {
        return (text, false);
    }
    let end = (0..=most).rev().find(|at| text.is_char_boundary(*at)).unwrap_or(0);
    (text.get(..end).unwrap_or_default(), true)
}
