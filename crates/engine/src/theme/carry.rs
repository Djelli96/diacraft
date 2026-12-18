//! The theme parts that shapes use, brought into another list of masters with them.
//!
//! A shape reads a theme by the numbers of its five scheme cells: its own, its master's, its styles', and where they say "the page's" its group's or its page's.
//! The part that answers a number is a part of the drawing that carries it, so each part that carries one of the numbers the shapes read comes with them, in the drawing's order, and the same
//! part answers in the other document as here. A number that no part carries takes the drawing's first part, which comes too. The page's own selecting cells are not a part, so the caller puts
//! them on the page sheet that the shapes are to follow.

use std::collections::BTreeSet;
use std::sync::Arc;

use diacraft_doc::{Document, MAX_SHAPE_DEPTH, Owner, ShapeList, ShapeRef, Theme};

use super::allow::Reading;
use super::apply::add_theme_part;
use super::custom::CUSTOM_SCHEME;
use crate::draw::Problem;

/// The numbers a part carries for the five cells of `apply::SELECTORS` that pick a part: theme, colour, effect, connector and font schemes.
fn carried(part: &Theme) -> [Option<u32>; 5] {
    [&part.theme_scheme_id, &part.color_scheme_id, &part.effect_scheme_id, &part.connector_scheme_id, &part.font_scheme_id]
        .map(|id| id.as_ref().map(|id| id.scheme_enum))
}

/// The numbers the shapes read, each with which of the five cells reads it, over `shapes` and their members.
fn read_by(reading: &Reading<'_>, shapes: &ShapeList, path: &mut Vec<u32>, page: u32, used: &mut BTreeSet<(usize, u32)>) {
    if path.len() >= MAX_SHAPE_DEPTH {
        return;
    }
    for (position, shape) in shapes.iter().enumerate() {
        let Ok(position) = u32::try_from(position) else { return };
        if shape.del {
            continue;
        }
        path.push(position);
        let at = ShapeRef { owner: Owner::Page(page), path: path.clone() };
        for (cell, number) in reading.shown(&at).into_iter().take(5).enumerate() {
            if number != 0 && number != CUSTOM_SCHEME {
                used.insert((cell, number));
            }
        }
        read_by(reading, &shape.children, path, page, used);
        path.pop();
    }
}

/// Adds to `target` the theme parts of `from` that the shapes of its page `page` read, those that `target` does not hold already.
///
/// # Errors
/// In words: the page is not there, or `target` may hold no more themes.
pub(crate) fn carry_parts(target: &mut Document, from: &Document, page: u32) -> Result<(), Problem> {
    let reading = Reading::new(from, page)?;
    let shapes = from.page(page).map(|held| held.shapes.clone()).unwrap_or_default();
    let mut used = BTreeSet::new();
    read_by(&reading, &shapes, &mut Vec::new(), page, &mut used);
    let unheld = used.iter().any(|(cell, number)| !from.themes.iter().any(|part| carried(part).get(*cell) == Some(&Some(*number))));
    let wanted: Vec<&Arc<Theme>> = from
        .themes
        .iter()
        .enumerate()
        .filter(|(at, part)| {
            let numbers = carried(part);
            (*at == 0 && unheld) || used.iter().any(|(cell, number)| numbers.get(*cell) == Some(&Some(*number)))
        })
        .map(|(_, part)| part)
        .collect();
    for part in wanted {
        if !target.themes.iter().any(|held| held.bytes == part.bytes) {
            add_theme_part(target, &part.bytes)?;
        }
    }
    Ok(())
}
