//! The field rows a VSDX file is given.
//!
//! A program that reads a VSDX file takes a field row with an empty `Format` for a field that shows nothing (an empty picture gives empty text), a text with no `U` for a number it cannot read,
//! and a date with no `U` for the same. The rows a drawing may hold that lack what the file needs are of three kinds, none of which is made by this build's `text.insert_field` any more:
//!
//! * **The rows an `.odg` gives** (`diacraft_odg`'s reader): a `Value` cell alone, whose formula is `PAGENUMBER()`, `PAGECOUNT()`, `FILENAME()` or `NOW()` and whose value is the text the field showed
//!   (`5`, `plan.odg`, `11/27/2026 3:28 PM`): no `Type`, no `Format` and no unit.
//! * **The rows of an older build**: a field made with an empty `Format`, a master of the Organization Chart Shapes with two of them, and the cached text of an instance's own `F="Inh"` row with no `U`.
//! * **The row a program of another kind wrote**, with a picture or without, whose text says no unit.
//!
//! **What a row is given** is what a row this build makes has, and nothing a row already says is changed: the `Type` of the field's kind (the cell's own, or the kind of the formula for a row with none:
//! a number for the page number and the page count, a date for `NOW()` and the document dates, a text for the rest), the `Format` of that kind (`default_format`: `@`, `esc(0)` or `{<211>}`, and
//! `h:mm tt` for a time that shows no date) in a cell of its own that says `STR`, and **`STR` on a text** in `Value`. A date that shows as text no `U` says (`11/27/2026 3:28 PM`) is given `U` `DATE` and
//! the date as `YYYY-MM-DDThh:mm:ss`, read from the text when it reads as a date of the forms DiaCraft reads (`draw::shapedata`) and, when it does not (a time, a date in another
//! language), **from the drawing's own times** (its modification time, then its creation time: a saved `NOW()` is the moment of the save), so that the rows are the same whenever the
//! save is made; a drawing that holds neither keeps the text it has. A number says no unit.
//!
//! **Only what is empty or missing.** A `Format` that holds a picture, one that holds a formula, a `Type` that is there and a unit that is there are left as they are: a file's own cells keep what they
//! had. A row that inherits (the shape has a master, or stands for a shape of one) takes its `Type` and its `Format` from the master's row, which the master's own shape is given in its turn, and is
//! given only the unit of a text its cell caches. It is the copy of the drawing a writer is given that is changed: the drawing the person has is not (a save that adopts the model the file reads as,
//! [`super::adopts_by_working_file`], gives the drawing the rows).
//!
//! **Another program's rows are left whole** (owner, 2026-12-08): in a drawing whose units are not DiaCraft's to state (`diacraft_doc::units_are_ours_to_state`: the package of another
//! program) no row is given a `Type`, a `Format`, a unit or any other text, whether it inherits from its master or not: another program's field rows keep the cells that program wrote, the
//! `Value` as it was read among them (owner, 2026-12-07). The pass completes the rows of a drawing whose units are DiaCraft's to state alone.
/// The date a field's text says, as `YYYY-MM-DDThh:mm:ss`: the text read as a date, or the drawing's own time.
/// The row given what it lacks. → the row, when it changed. `inherits`: the shape takes rows from a master's shape.
mod tests {
}
