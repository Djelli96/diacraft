//! A shape's tier 2.

use super::names::Gone;
use crate::ext::line_place::LinePlace;
use crate::ext::native::runs_joined;
use crate::ext::payload::{Glue, Riding};
use crate::ext::units::Units;
use diacraft_doc::{CellName, Cells, Section, ShapeType, Sheet, Text, TextPart};
use std::collections::BTreeSet;
use std::sync::Arc;

/// A shape's tier 2.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Tier2 {
    pub id: Option<u32>,
    pub name: Option<String>,
    pub name_u: Option<String>,
    pub master: Option<u32>,
    pub master_shape: Option<u32>,
    /// The kind of the shape, when it is not the one the reader gives (`Shape`): only `Guide`, which has no element of its own in ODF.
    pub kind: Option<ShapeType>,
    /// The cells of the shape's own sheet that replace what the reader rebuilt, and are in the model.
    pub cells: Cells,
    /// The places among [`Tier2::cells`] that a read measures from the corner of the group the shape is in, in what the check of the file made compares and in no other data.
    pub measured: Vec<CellName>,
    /// Optional group-relative positions of the native output, kept verbatim when the style is refreshed.
    pub member_positions: Option<String>,
    /// The pin and the turn of a line or a connector in a group, where its ends do not say them ([`crate::ext::line_place`]).
    pub line_place: Option<LinePlace>,
    /// The sections that replace what the reader rebuilt, whole, in the order written.
    pub sections: Vec<Arc<Section>>,
    /// The shape's whole text, when it is not what the reader rebuilt.
    pub text: Option<Text>,
    /// The shape is a picture whose text is in the `draw:image` of its frame.
    pub image_words: bool,
    /// The text ends in a line break that the markup has no paragraph for ([`crate::ext::last_break`]), whether or not the whole text is carried.
    pub text_end: bool,
    /// The shell of the shape's VSDX data (`shell::shape_shell`): its attributes and elements, `Data1` to `Data3`, its deleted flag, its kind, and its slots.
    pub vsdx: Option<Arc<diacraft_doc::Shape>>,
    /// The foreign data of the shape beyond its picture (`shell::foreign_shell`).
    pub foreign: Option<diacraft_doc::ForeignData>,
    /// What the element the shape was read from held and the stand-in custom shape written for it takes nowhere (a callout's point, a 3-D scene's camera, lights and solids, a
    /// frame's image map or contour): attributes and children, read back beside the element's own kept markup (`shell::markup_shell`).
    pub markup: Option<diacraft_doc::Kept>,
    /// The glue of the ends of a segment the file holds as a polyline or a path: at most one for each end.
    pub connects: Vec<Glue>,
    /// What the reader rebuilt and the model does not have.
    pub gone: Vec<Gone>,
    /// The record of an extrusion made from values the shape takes from its theme, master or style sheet (`extrusion::Record`, `shape-effects.md`), as the attribute has it.
    pub inherited_extrusion: Option<String>,
    /// The units of the lengths the reader would give another unit. They ask for no `id` and have no fingerprint.
    pub units: Units,
    /// The fingerprints of the outputs of the items above (tier 3), by the local name of the attribute (`fp-text`, `fp-s-Geometry-0`), each as the file has
    /// it: a value that is no fingerprint is kept as it is, so that a save that changes nothing writes the same attribute.
    pub fps: std::collections::BTreeMap<String, String>,
}

impl Tier2 {
    /// The sections a text's markers name: `Character`, `Paragraph` and `Field`.
    pub(crate) const TEXT_ROWS: [&'static str; 3] = ["Character", "Paragraph", "Field"];

    /// Whether it carries the rows of the shape's text (a `Character`, `Paragraph` or `Field` section, or the removal of one) **without the text itself**: a text the file says in its
    /// characters whose formatting the markup cannot say whole, so its rows ride over what the markup gives. They are the text's formatting, and are judged by its fingerprint (`fp-format`).
    pub(crate) fn carries_text_rows(&self) -> bool {
        self.sections.iter().any(|s| Tier2::TEXT_ROWS.contains(&s.name.as_str()))
            || self.gone.iter().any(|g| matches!(g, super::super::names::Gone::Section(k) if Tier2::TEXT_ROWS.contains(&k.name.as_str())))
    }

    /// Puts the text `text` in it as it rides ([`runs_joined`]), over the text it carried or said was gone.
    pub(crate) fn put_text(&mut self, text: &Text) {
        self.text = Some(Text { parts: runs_joined(text), ..Text::default() });
        self.gone.retain(|g| *g != Gone::Text);
    }

    /// **A text and the rows its markers name ride together**: the text `text` with its markers, and every section of `sheet` that a marker can name, each in place of the one carried. A row that
    /// rides has the model's number, and the reader numbers the rows of a text by the spans it finds and by the script of their letters: a paragraph break alone, two runs of one look and a row no
    /// character uses have no span, and one span style over two scripts makes two rows. So a section put over the reader's rows with the reader's own markers left gives the formats of one run to
    /// another.
    pub(crate) fn put_text_with_rows(&mut self, text: &Text, sheet: &Sheet) {
        self.put_text(text);
        // (A key is carried whole, each section the sheet has of it: [`crate::ext::section_twins`].)
        let rows: Vec<Arc<Section>> = sheet.sections.iter().filter(|s| Tier2::TEXT_ROWS.contains(&s.name.as_str())).cloned().collect();
        let put: BTreeSet<(&str, Option<u32>)> = rows.iter().map(|s| (s.name.as_str(), s.ix)).collect();
        self.sections.retain(|s| !put.contains(&(s.name.as_str(), s.ix)));
        self.gone.retain(|g| !matches!(g, Gone::Section(key) if put.contains(&(key.name.as_str(), key.ix))));
        self.sections.extend(rows.iter().cloned());
    }

    /// The bytes of the characters a text shows, those of its fields included.
    pub(crate) fn text_bytes(text: &Text) -> usize {
        let shown = text.parts.iter().map(|part| match part {
            TextPart::Chars(chars) | TextPart::Fld { text: chars, .. } => chars.len(),
            _ => 0,
        });
        shown.fold(0, usize::saturating_add)
    }

    /// Leaves the rows of a text that is too long to ride to the markup: none of them is carried, and none is said to be gone.
    pub(crate) fn leave_text_rows(&mut self, riding: Option<Riding>, gone: &mut Vec<Gone>) {
        if riding != Some(Riding::TooLong) {
            return;
        }
        let of_the_text = |name: &str| Tier2::TEXT_ROWS.contains(&name);
        self.sections.retain(|s| !of_the_text(s.name.as_str()));
        gone.retain(|g| !matches!(g, Gone::Section(key) if of_the_text(key.name.as_str())));
    }

    /// Whether it carries units and nothing else: the file made is not read again for them.
    pub(crate) fn holds_units_alone(&self) -> bool {
        !self.units.is_empty() && self.id.is_none() && self.holds_nothing_but_id()
    }

    /// Whether it carries nothing beside the id: no cell, section, text, name, master or removal.
    pub(crate) fn holds_nothing_but_id(&self) -> bool {
        self.name.is_none()
            && self.name_u.is_none()
            && self.master.is_none()
            && self.master_shape.is_none()
            && self.kind.is_none()
            && self.cells.is_empty()
            && self.sections.is_empty()
            && self.text.is_none()
            && self.vsdx.is_none()
            && self.foreign.is_none()
            && self.markup.is_none()
            && self.inherited_extrusion.is_none()
            && self.connects.is_empty()
            && self.line_place.is_none()
            && !self.image_words
            && !self.text_end
            && self.gone.is_empty()
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/payload/tier2/tests.rs"]
mod tests;
