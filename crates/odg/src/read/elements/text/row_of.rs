//! The row the own text of a content element (a paragraph or a span) is on, once it has some, and the element, whose own text says the script type the run's language is read through.

use diacraft_container::xml::{El, Node};

/// The row the own text of a content element (a paragraph or a span) is on, once it has some, and the element, whose own text says the script type the run's language is read through.
pub(super) struct RowOf<'t> {
    pub(super) ix: Option<u32>,
    pub(super) el: &'t El,
}

impl<'t> RowOf<'t> {
    pub(super) fn of(el: &'t El) -> RowOf<'t> {
        RowOf { ix: None, el }
    }

    /// The text nodes the element holds itself, in order: the characters of its own run. What a span or a field inside it holds is the run of its own.
    pub(super) fn own_text(&self) -> impl Iterator<Item = &'t str> + use<'t> {
        self.el.children.iter().filter_map(|node| if let Node::Text(t) | Node::CData(t) = node { Some(t.as_str()) } else { None })
    }
}
