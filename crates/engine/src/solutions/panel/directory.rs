//! **The panel directory**.
//!
//! A Panel Directory writes its text again after an edit, for the enclosures of its own page, else of the drawing: a heading for each and one line for each space. A line is the number, a
//! tab, and the circuit's name, "Spare" for a free space, "Filler" for a filler, or "Unnamed breaker"; the second space of a double-pole breaker says "tied to" the first. The master
//! locks the text against typing.

use std::collections::HashMap;

use diacraft_doc::Document;

use super::enclosure::{Grid, Part, Word};
use super::{Edits, PageSurvey, Survey};
use crate::draw::{MAX_TEXT_CHARS, Problem, set_text, text_view};

/// The lines of one enclosure, appended to `text`.
fn lines(text: &mut String, page: &PageSurvey, grid: &Grid, by_id: &HashMap<u32, &Part>) {
    for space in 1..=grid.spaces {
        let value = match page.seats.taken.get(&(grid.id, space)).and_then(|id| by_id.get(id).map(|part| (*id, *part))) {
            None => "Spare".to_owned(),
            Some((id, part)) => {
                let first = page.seats.of.get(&id).map_or(space, |at| at.place.first);
                if first != space {
                    format!("tied to {first}")
                } else if part.word == Word::Filler {
                    "Filler".to_owned()
                } else if part.circuit.is_empty() {
                    "Unnamed breaker".to_owned()
                } else {
                    part.circuit.clone()
                }
            }
        };
        text.push('\n');
        text.push_str(&format!("{space}\t{value}"));
    }
}

/// The text of a directory of page `on`: the enclosures of that page, else of the drawing.
fn listing(found: &Survey, on: u32) -> String {
    let own: Vec<&PageSurvey> = found.pages.iter().filter(|page| page.id == on && !page.parts.grids.is_empty()).collect();
    let pages: Vec<&PageSurvey> = if own.is_empty() { found.pages.iter().collect() } else { own };
    let enclosures: usize = pages.iter().map(|page| page.parts.grids.len()).sum();
    if enclosures == 0 {
        return "No enclosure in the drawing".to_owned();
    }
    let mut text = String::new();
    let mut number = 0_usize;
    for page in pages {
        let by_id: HashMap<u32, &Part> = page.parts.parts.iter().map(|part| (part.id, part)).collect();
        for grid in &page.parts.grids {
            number = number.saturating_add(1);
            // 64 enclosures of 24 spaces of 120 characters are past the most a shape's text holds: the list stops and says so.
            if text.chars().count() > MAX_TEXT_CHARS / 2 {
                text.push_str("\n\nand more enclosures");
                return text;
            }
            if !text.is_empty() {
                text.push_str("\n\n");
            }
            if enclosures == 1 {
                text.push_str(&format!("Panel ({} spaces)", grid.spaces));
            } else {
                text.push_str(&format!("Panel {number} ({} spaces)", grid.spaces));
            }
            lines(&mut text, page, grid, &by_id);
        }
    }
    text
}

/// Writes the directories of the drawing again where their text differs.
pub(super) fn follow(doc: &mut Document, found: &Survey, edits: &mut Edits) -> Result<(), Problem> {
    for page in &found.pages {
        let mut listed: Option<String> = None;
        for part in page.parts.parts.iter().filter(|p| p.word == Word::Directory) {
            let text = listed.get_or_insert_with(|| listing(found, page.id)).clone();
            let shows = text_view(doc, page.id, part.id).is_some_and(|view| view.fields.is_empty() && view.chars == text);
            if !shows && edits.allow_directory() {
                set_text(doc, page.id, part.id, &text)?;
            }
        }
    }
    Ok(())
}
