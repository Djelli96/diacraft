//! The notes of a save that speak once for the whole of it.

use std::collections::BTreeSet;

use diacraft_doc::Document;

use super::save_note::SaveNote;

/// What a save counts for the notes that speak once for the whole of it.
#[derive(Clone, Debug, Default)]
pub(crate) struct SaidOnce {
    /// How many polyline outlines the save wrote as rectangles.
    pub(crate) rectangles: usize,
    /// The shapes whose words this save writes and another program shows otherwise, by the `ID` of the page and their own.
    pub(crate) plain_words: BTreeSet<(u32, u32)>,
}

impl SaidOnce {
    /// Puts the notes of the save of `doc` among `notes`: that of the rectangles first, for a caller shows the first of them and there is one note for each rectangle, and that of the words last, with the first such
    /// shape of the drawing.
    pub(crate) fn put(&self, notes: &mut Vec<SaveNote>, doc: &Document) {
        if self.rectangles > 0 {
            notes.insert(0, SaveNote::OutlinesOverBudget { shapes: self.rectangles });
        }
        let on = |page: u32| self.plain_words.range((page, 0)..=(page, u32::MAX)).next().map(|(_, shape)| *shape);
        let first = doc.pages.iter().enumerate().find_map(|(at, page)| Some((at, on(page.id)?)));
        notes.extend(first.map(|(page, shape)| SaveNote::TextShownPlain { page, shape, shapes: self.plain_words.len() }));
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/save/said_once/tests.rs"]
mod tests;
