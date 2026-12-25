//! The look of a new shape's text in a save into a file: which texts have one, what stays of the markup they were read from, and the fields that become elements.

use std::borrow::Cow;
use std::collections::HashMap;

use diacraft_doc::{OdfText, RawAttrs, RawElement, Row, Shape, TextPart, copied_text, without_names};

use super::FieldKind;
use crate::write::WriteError;
use crate::write::elements::frame::Editor;
use crate::write::elements::shapes::MOST_KEPT_PER_SHAPE;
use crate::write::markup::emit::Pfx;
use crate::write::markup::kept::{Need, declared_by};
use crate::write::markup::scan::{DR3D_URI, DRAW_URI, ScanPage};
use crate::write::model::bounded_element;
use crate::write::model::runs_model::field_text_ok;

/// The sections whose rows say how a text looks.
const LOOK_ROWS: [&str; 2] = ["Character", "Paragraph"];

impl Editor<'_, '_> {
    /// Whether the text of `shape` has more to say than its characters: a row of cells, a marker, a field, a mark or a link. **A text that has not is written as its characters alone**, and costs
    /// the save no second pass.
    pub(in crate::write) fn text_has_a_look(&mut self, shape: &Shape) -> Result<bool, WriteError> {
        let Some(text) = shape.text.as_deref() else { return Ok(false) };
        self.work.charge_steps(text.parts.len().saturating_add(shape.sheet.sections.len()))?;
        let looks = shape.sheet.sections.iter().filter(|section| LOOK_ROWS.contains(&section.name.as_str()));
        Ok(text.parts.iter().any(|part| !matches!(part, TextPart::Chars(_)))
            || looks.flat_map(|section| section.rows.iter()).any(|row| !row.cells.is_empty())
            || text.ext.get().is_some_and(|held| holds_an_element(&held.odf)))
    }

    /// What a new shape's text in a save into a file takes of the markup it was read from: **its links and fields, and no style name, no list and no name of an element** ([`copied_text`]). A
    /// common style that the file holds may be named by them.
    pub(super) fn copied_markup(&mut self, held: &OdfText, page: &ScanPage, pfx: &Pfx) -> Result<OdfText, WriteError> {
        let runs = held.paragraphs.iter().map(|paragraph| paragraph.runs.len().saturating_add(1)).fold(0, usize::saturating_add);
        self.work.charge_steps(runs)?;
        Ok(copied_text(held, |el| bounded_element(el, MOST_KEPT_PER_SHAPE).then(|| self.copied_element(el, page, pfx))))
    }

    /// The mark `el` of a text as the shape being written has it: as it is held in a drawing written from the model; in a save into a file without the name of its element, and `None` for a drawing
    /// object, whose styles and names are those of the text it was copied from.
    pub(super) fn copied_mark<'m>(&self, el: &'m RawElement, page: &ScanPage, pfx: &Pfx) -> Option<Cow<'m, RawElement>> {
        if self.work.model_path {
            return Some(Cow::Borrowed(el));
        }
        let drawn = matches!(self.name_uri(el, page, pfx).as_deref(), Some(DRAW_URI | DR3D_URI));
        (!drawn).then(|| Cow::Owned(self.copied_element(el, page, pfx)))
    }

    /// `el` as another element: without its own name, without the names of styles that the file has no common style of, and without the declarations that say what the place says already.
    fn copied_element(&self, el: &RawElement, page: &ScanPage, pfx: &Pfx) -> RawElement {
        let attrs = without_names(&el.attrs, |style| self.commons.contains(style));
        let said_here = |name: &str, uri: &str| {
            declared_by(name).is_some_and(|prefix| self.need(page, prefix, pfx, (false, Some(uri))) == Need::Bound(uri.to_owned()))
        };
        let attrs = RawAttrs::from_pairs(attrs.iter().filter(|(name, value)| !said_here(name, value)));
        RawElement { name: el.name.clone(), attrs, children: el.children.clone() }
    }
}

/// Whether the text of `shape` keeps an element or a mark of the markup it was read from, which are written against the bindings of the element that holds the pages.
pub(in crate::write) fn holds_text_markup(shape: &Shape) -> bool {
    let Some(text) = shape.text.as_deref() else { return false };
    let marks = || text.parts.iter().any(|part| matches!(part, TextPart::OdfRaw(_)));
    marks() || text.ext.get().is_some_and(|held| holds_an_element(&held.odf))
}

/// Whether a run of the markup is an element that is no span.
fn holds_an_element(held: &OdfText) -> bool {
    held.paragraphs.iter().flat_map(|paragraph| &paragraph.runs).any(|run| run.element.is_some() && run.style.stamp.is_none())
}

/// How many fields of the text of `shape`, a new shape or a group, a save into an `.odg` file writes as the characters they show: all but the page numbers, the page counts and the file names.
pub fn fields_without_element(shape: &Shape) -> usize {
    let rows: HashMap<u32, &Row> = shape
        .sheet
        .sections
        .iter()
        .filter(|section| section.name.as_str() == "Field")
        .flat_map(|section| section.rows.iter())
        .filter_map(|row| Some((row.ix?, &**row)))
        .collect();
    let parts = shape.text.iter().flat_map(|text| text.parts.iter());
    let written_as_text = |part: &&TextPart| match part {
        TextPart::Fld { ix, text } => !field_text_ok(text) || new_field_kind(&rows, *ix, text).is_none(),
        _ => false,
    };
    parts.filter(written_as_text).count()
}

/// The element of a field of a new shape in a save into a file. A date is the characters it shows: another program would show it in a form of its own.
pub(super) fn new_field_kind(rows: &HashMap<u32, &Row>, ix: u32, shown: &str) -> Option<FieldKind> {
    super::field_kind(rows, ix, shown).filter(|kind| !matches!(kind.local, "date" | "time"))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/model/text_model/new_look/tests.rs"]
mod tests;
