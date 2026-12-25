//! What the markup says of a cell once a save writes the attribute of another anew.

use diacraft_doc::{FormulaSlot, Sheet};

use crate::write::elements::own::{Said, Tier2Delta};
use crate::write::styling::fx::Fill;
use crate::write::styling::gradient::SWITCH;
use crate::write::styling::stylemap::{MARGINS, StyleEdit};

/// The pattern of a fill.
const PATTERN: &str = "FillPattern";

/// The number and the size of each line end.
const ENDS: [(&str, &str); 2] = [("BeginArrow", "BeginArrowSize"), ("EndArrow", "EndArrowSize")];

/// **A cell that DiaCraft's data carries, for it holds a formula, is judged by the markup, and `edit` may write that markup for another cell**: the arrow of a line end has the size in it, the four margins are written together, and the kind of a fill says
/// the pattern and whether there is a gradient. A theme that takes an arrow away, or a color set over the gradient of a theme, does so, and the cell itself is as it was. `delta` notes what the markup says of each such
/// cell of `sheet` now.
pub(super) fn cells(edit: &StyleEdit, sheet: &Sheet, delta: &mut Option<Tier2Delta>) {
    let mut note = |cell: &'static str, said: Said| {
        if sheet.cells.get(cell).is_some_and(|held| held.formula != FormulaSlot::Absent) {
            delta.get_or_insert_default().restated.push((cell, said));
        }
    };
    let changed = |cell: &str| edit.changes.iter().find(|(name, _)| *name == cell).map(|(_, value)| value.as_ref().and_then(|value| value.number));
    for (arrow, size) in ENDS {
        if changed(arrow).is_none() && changed(size).is_none() {
            continue;
        }
        let shown = |cell: &str| changed(cell).unwrap_or_else(|| edit.line.iter().find(|(name, _)| *name == cell).map(|(_, number)| *number));
        let drawn = shown(arrow).is_some_and(|number| number != 0.0);
        note(size, if drawn { Said::Number(shown(size).unwrap_or(2.0)) } else { Said::Nothing });
    }
    if MARGINS.iter().any(|(name, _)| changed(name).is_some()) {
        for (name, _) in MARGINS {
            let written = edit.margins.iter().find(|(held, _)| *held == name).and_then(|(_, value)| value.as_ref());
            note(name, written.and_then(|value| value.number).map_or(Said::Nothing, Said::Number));
        }
    }
    let (pattern, switch) = match (edit.fx_off.or(edit.fill_kind), edit.fx, changed(PATTERN)) {
        (Some("none"), ..) => (Said::Number(0.0), Said::Number(0.0)),
        (Some(_), ..) => (Said::Number(1.0), Said::Number(0.0)),
        // A gradient is judged with its stops, and a style with no fill of its own by none.
        (None, Some(fill), _) if Fill::is_gradient(&fill) => (Said::Unjudged, Said::Unjudged),
        (None, _, Some(None)) => (Said::Unjudged, Said::Unjudged),
        (None, _, Some(Some(kind))) if kind == 0.0 || kind == 1.0 => return note(SWITCH, Said::Number(0.0)),
        _ => return,
    };
    note(PATTERN, pattern);
    note(SWITCH, switch);
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/changes/compare/classify_shape/restated/tests.rs"]
mod tests;
