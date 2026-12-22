//! The text a field shows: the result of the `Value` cell of a `Field` row, put through the row's `Format`
//! picture. The pictures are the ones `FORMAT` reads, so a field shows what `FORMAT(value, picture)` gives.
//!
//! **Project rule (ours; the specs say only that `Format` turns the value into text).** A picture that is empty leaves a text as it is, and a number as plain digits
//! (the form); a date or a duration with no picture is not worked out here (`None`: the caller keeps the text the field already shows), since no document says what the default
//! picture of a date is. A length whose cell names no unit (the drawing's default unit) shows in inches. A value that is an error, a colour, a point or an unsupported function's has no text (`None`).
//! **A field whose value is a colour shows the number that names it**, which a caller makes of it with [`colour_as_number`]
//! before [`field_text`]: only a colour that no number names is left a colour, and has no text.
//!
//! **A text a shape inherits from its master** (the last sentence) shows, in each field, the shape's own
//! `Field` row of that `IX`, and not the characters stored in the master's `fld` (those are the master's own displayed form). [`inherited_parts`] is **the one reader of such a
//! text** (project rule): the renderer, the engine's text readers (the editors, Find, copy as text, `text.update_fields`) and the text measure read it.
//! It reads what was saved, as a viewer does: the row's `Value` found by inheritance (the instance's own row merged over the master's) through the row's `Format`, a `Type` 5
//! row's plain number as a date serial. **A row the shape does not hold** (no cell of it is the shape's own) is the master's, whose displayed form is the
//! master's stored characters, and those stand; so does a value that has no text (an error, a point, a colour that no number names).
use crate::picture::{self, Cast, Locale, Subject};
use crate::store::{datetime_to_serial, decode, serial_to_iso};
use crate::strnum::format_number;
use crate::value::Value;
pub const MAX_INHERITED_FIELDS: usize = 1_024;

/// The `Type` of a date field.
const DATE_TYPE: f64 = 5.0;

/// The text `value` shows through the picture `picture` (a `Field` row's `Format`), in the marks of the language `language` (`en-US` when `None`); `None` when it is no text this can say
/// (see the module).
pub fn as_field_value(value: Value, type_cell: Option<f64>) -> Value {
/// (`Evaluator::needs_working_out`), and `None` when it reads the cell as saved. The text a field shows is read through one ([`saved_field_text_with`]).
/// The text the field `ix` of a text that the shape `at` inherits from its master shows, in the marks of `language`: the shape's `Field` row of that `IX`, its
/// `Value` as saved through its `Format` ([`field_text`], [`as_field_value`]). `None` when the shape holds no cell of the row (the master's characters are its displayed form),
pub fn saved_field_text_with(res: &Resolver<'_>, at: &ShapeRef, ix: u32, language: Option<&str>, worked: Worker<'_>) -> Option<String> {
    let type_cell = kind.and_then(|k| crate::strnum::parse_decimal(k.0));
/// master's stored characters where that gives none. The language is the drawing's. Borrowed when no field shows other characters; at most [`MAX_INHERITED_FIELDS`] distinct
/// fields are worked out, each once however often the text names it.
pub fn inherited_parts_with<'p>(res: &Resolver<'_>, at: &ShapeRef, parts: &'p [TextPart], worked: Worker<'_>) -> Cow<'p, [TextPart]> {
/// [`inherited_text`] through a reader that works out the cells a field's value follows ([`saved_field_text_with`]).
mod tests {
    use std::sync::Arc;

    use super::*;

        let parts =
            res.master_step(&at).ok().flatten().and_then(|step| res.shape(&step.shape)).and_then(|m| m.text.clone()).expect("the master's text");
}
