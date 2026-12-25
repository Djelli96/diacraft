//! The rows of text formatting that the text of a shape names, and what a save is asked of the others.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{RowKey, Section, Shape, ShapeRef, SheetRef, Text, TextPart};

use super::shape::shows_words;
use super::{Compare, RESOLVE_STEPS};

impl Compare<'_> {
    /// The rows that the words of the shape `before`, at `at`, name, where the save need not write the others: a splice, and a save to a VSDX file, which leaves out each row past the first that no
    /// words use (`diacraft_vsdx`'s `pages/text_rows.rs`). `None` where every row is asked for: the model writer's `.odg`, and a shape that holds no row past the first.
    pub(super) fn rows_its_words_name(&self, before: &Shape, at: &ShapeRef) -> Option<HashSet<(u8, u32)>> {
        if self.splice.is_some() {
            return Some(text_rows(before.text.as_deref()));
        }
        let of_letters = |section: &&Arc<Section>| matches!(section.name.as_str(), "Character" | "Paragraph" | "Tabs");
        let more = before.sheet.sections.iter().filter(of_letters).any(|section| section.rows.iter().any(|row| row.ix.is_some_and(|ix| ix > 0)));
        if self.reads_odg() || !more || !self.meter.charge(RESOLVE_STEPS) {
            return None;
        }
        // A shape with no text of its own shows its master's, whose marks name the shape's rows too.
        let of_the_master = || {
            let resolver = self.resolver_before();
            let step = resolver.master_step(at).ok().flatten()?;
            resolver.shape(&step.shape)?.text.as_deref()
        };
        let shown = before.text.as_deref().or_else(of_the_master);
        // The words are walked for their marks, and a master's for each shape that shows them: they are charged before the walk.
        if !self.meter.charge(shown.map_or(0, |text| text.parts.len())) {
            return None;
        }
        Some(text_rows(shown))
    }

    /// Whether the row is one of text formatting that the text of the shape in hand names nothing by and that the save may leave out ([`Compare::rows_its_words_name`]). A VSDX file holds the first
    /// row of a section.
    pub(super) fn unnamed_row(&self, section: &str, key: Option<&RowKey>) -> bool {
        let (Some(named), Some(RowKey::Ix(ix))) = (self.named_rows.as_ref(), key) else { return false };
        let written = self.splice.is_none() && *ix == 0;
        !written && code_of(section).is_some_and(|code| !named.contains(&(code, *ix)))
    }

    /// Whether every row of the section, which the file does not hold, is one that the text of the shape names nothing by ([`Compare::unnamed_row`]): words typed over a text that had a second format
    /// can leave a section with no row at all. **Row 0 of a text section formats the letters before the first mark**, so it says something while the shape shows words.
    pub(super) fn unnamed_section(&self, sheet: &SheetRef, section: &Section) -> bool {
        let name = section.name.as_str();
        if self.named_rows.is_none() || code_of(name).is_none() || !section.cells.is_empty() || !self.meter.charge(section.rows.len()) {
            return false;
        }
        let SheetRef::Shape(at) = sheet else { return false };
        let text = self.resolver_before().shape(at).and_then(|shape| shape.text.as_deref());
        // A hostile sheet holds many sections of one name, and each asks this: the words are charged before they are looked at.
        if !self.meter.charge(text.map_or(0, |text| text.parts.len())) {
            return false;
        }
        let shown = text.is_some_and(shows_words);
        section.rows.iter().filter(|row| !row.del).all(|row| {
            let key = row.key(name);
            self.unnamed_row(name, key.as_ref()) && !(shown && key == Some(RowKey::Ix(0)))
        })
    }
}

/// The code of a section whose rows a text names.
fn code_of(section: &str) -> Option<u8> {
    match section {
        "Character" => Some(b'C'),
        "Paragraph" => Some(b'P'),
        "Tabs" => Some(b'T'),
        _ => None,
    }
}

/// The rows of `Character`, `Paragraph` and `Tabs` that a text names, as (the first letter of the section, `IX`): a marker names its row for the characters (and fields) that follow it, so a run
/// whose words were deleted names none.
pub(super) fn text_rows(text: Option<&Text>) -> HashSet<(u8, u32)> {
    let mut named = HashSet::new();
    let (mut character, mut paragraph, mut tabs) = (None, None, None);
    for part in text.into_iter().flat_map(|t| t.parts.iter()) {
        match part {
            TextPart::Cp(ix) => character = Some(*ix),
            TextPart::Pp(ix) => paragraph = Some(*ix),
            TextPart::Tp(ix) => tabs = Some(*ix),
            TextPart::Chars(chars) if !chars.is_empty() => {
                named.extend(character.map(|ix| (b'C', ix)));
                named.extend(paragraph.map(|ix| (b'P', ix)));
                named.extend(tabs.map(|ix| (b'T', ix)));
            }
            TextPart::Fld { .. } => {
                named.extend(character.map(|ix| (b'C', ix)));
                named.extend(paragraph.map(|ix| (b'P', ix)));
            }
            _ => {}
        }
    }
    named
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/check/compare/rows_of_text/tests.rs"]
mod tests;
