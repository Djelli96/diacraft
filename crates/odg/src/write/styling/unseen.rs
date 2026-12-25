//! The fill and the line of a picture whose outline shows neither.
//!
//! DiaCraft fills and strokes the outline of a picture, its `Geometry` sections, and a picture that has none, or one that is not stroked, shows no border whatever its line pattern says. A frame of
//! an ODF file has no outline of its own: its style alone says the border and the ground. The style therefore says what the picture shows, and the cells ride in DiaCraft's data.

use std::borrow::Cow;

use diacraft_doc::{Cell, Sheet, Value};

use super::stylemap::{GRAPHIC, Op, Val};
use crate::ext::native::Display;
use crate::read::values::names::Ns;
use crate::write::elements::geometry::shown::painted;

/// The pattern cells of a fill and of a line, each with the attribute that says it.
const PATTERNS: [(&str, &str); 2] = [("FillPattern", "fill"), ("LinePattern", "stroke")];

/// The sheet the style of a picture is written from: `look` with no fill and no line where no section the picture shows has one. **A frame read from a file that holds no section is left as its
/// cells say**: the reader makes none, and the border is the file's own.
pub(crate) fn shown<'s>(own: &Sheet, look: Cow<'s, Sheet>, read: bool) -> Cow<'s, Sheet> {
    if read && !own.sections.iter().any(|s| s.name.as_str() == "Geometry") {
        return look;
    }
    let (fills, strokes) = painted(own);
    let mut look = look;
    for ((name, _), seen) in PATTERNS.into_iter().zip([fills, strokes]) {
        if seen || number(&look, name) == Some(0.0) {
            continue;
        }
        let sheet = look.to_mut();
        super::shadow::put(sheet, name, Value::from_text("0"));
        if name == "FillPattern" {
            // A gradient is a fill too, which the switch turns on over any pattern.
            sheet.cells.remove("FillGradientEnabled");
        }
    }
    look
}

fn number(sheet: &Sheet, name: &str) -> Option<f64> {
    sheet.cells.get(name)?.value.as_ref()?.number()
}

/// After a style is made from the sheet [`shown`] gave: takes a pattern that is not the picture's own out of `names` (the cells written natively), so that DiaCraft's data carries the picture's, and
/// has one the markup gives and the picture does not hold said to be gone.
pub(crate) fn unsay(own: &Sheet, look: &Sheet, ops: &[Op], names: &mut Vec<&'static str>, display: &mut Display) {
    for (name, attribute) in PATTERNS {
        let none = ops.iter().rev().find(|o| o.prop == GRAPHIC && o.ns == Ns::Draw && o.local == attribute).map(|o| &o.val);
        if own.cells.get(name) == look.cells.get(name) || none != Some(&Val::Text("none".to_owned())) {
            continue;
        }
        names.retain(|n| *n != name);
        display.native.push((name, Some(Cell::constant(Value::from_text("0")))));
        if !own.cells.contains_key(name) {
            display.adds.push(name);
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/styling/unseen/tests.rs"]
mod tests;
