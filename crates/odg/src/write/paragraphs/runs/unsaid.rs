//! The cells of a run's or a paragraph's row that no attribute of its style gives back.

use diacraft_doc::{Cell, Row, Value};

fn number(row: &Row, name: &str) -> Option<f64> {
    row.cells.get(name).and_then(|cell| cell.value.as_ref()).and_then(Value::number)
}

/// Whether a face's cell names one: a number of 0, the text 0 and an empty text are the document's own face.
fn names_a_face(cell: &Cell) -> bool {
    match cell.value.as_ref() {
        Some(value) => match value.number() {
            Some(place) => place != 0.0,
            None => !matches!(value.text().trim(), "" | "0"),
        },
        None => false,
    }
}

/// **Whether `row` holds a cell that its style is written with and that the reader does not give back**: the attribute has no value for it, or a paragraph that is
/// no list's item has no place to say it. The rows of the text then ride in DiaCraft's data, as those with a formula do. What is said no other way and reads back as nothing at all is no loss: a
/// value that is the default of its cell, as the engine's own rows hold it.
pub(crate) fn row_holds_unsaid(row: &Row, paragraph: bool) -> bool {
    if !paragraph {
        // A size of 0 is written as the least a file takes, and of two strike-throughs the file says the double one.
        let both = number(row, "Strikethru") == Some(1.0) && number(row, "DoubleStrikethrough") == Some(1.0);
        return both || number(row, "Size") == Some(0.0);
    }
    // `normal` is the height the font gives, which no cell says. A row from 1 that says no alignment shows its master's or the one every row of a drawing starts from, and the reader gives it the
    // file's own, which is the left.
    if number(row, "SpLine") == Some(0.0) || (row.ix.is_some_and(|ix| ix > 0) && number(row, "HorzAlign").is_none()) {
        return true;
    }
    // The bullet's own cells are the list style's, and a paragraph that shows no bullet is in no list. A share of the size, -1, is the cell's default.
    let shows_a_bullet = number(row, "Bullet").is_some_and(|kind| kind != 0.0);
    let size = row.cells.get("BulletFontSize").is_some_and(|cell| cell.value.is_some() && number(row, "BulletFontSize") != Some(-1.0));
    let characters = row.cells.get("BulletStr").and_then(|cell| cell.value.as_ref()).is_some_and(|value| !value.text().is_empty());
    !shows_a_bullet && (size || characters || row.cells.get("BulletFont").is_some_and(names_a_face))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/paragraphs/runs/unsaid/tests.rs"]
mod tests;
