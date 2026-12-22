//! The unit of a text a cell holds: `STR`.
//!
//! **A text in `V` carries `U="STR"`.** A cell whose value is a text but says no unit is read, by a program that takes the `U` to say what `V` is, as a number it cannot read: the
//! Shape Data of a position showed `0 0` for a name and a title, and a field with no unit shows nothing. The unit belongs to the cell that holds the value, so **a cell an instance
//! holds of its own (`F="Inh"` and a cached result) says it too**: the unit of the master's cell is no unit of the instance's.
//!
//! **Which cells.** The catalogue says what a cell is ([`cell_info`]):
//!
//! * a cell of a text kind ([`ValueKind::Text`]: the label, prompt, format and sort key of a Shape Data row, a field's format, a hyperlink's address, a layer's name, ...) holds a text
//!   whatever it reads as (`0001` is a sort key, not a number), and an empty one is the empty text: all carry `STR`;
//! * a cell of any value (`vAny`: the `Value` of a Shape Data, user-defined or field row, and the cells of `Scratch`) holds a text when its `V` reads as one, and then carries `STR`;
//!   a number, an empty value and a colour (`#RRGGBB`: a colour needs no unit) are left as they are.
//!
//! A cell that says a unit already is never changed, and a cell with no value is not a text.
//!
//! **Whose cells they are**. A save into a file gives the unit only to a text the file does not hold (owner, 2026-12-07), so a text the file holds with no unit stays so, whoever
//! wrote the file. A writer that writes from the model has no file to compare with: it gives the unit only in a drawing whose units are DiaCraft's to state ([`units_are_ours_to_state`]), one that
//! came from no VSDX package or from one whose extended properties name DiaCraft. The text of the `User` and `Field` rows of another program's package is written as it was read: a file of the corpus
//! that a program wrote with a text and no unit in a `User` row came out of the trip through `.diacraft` with `STR`, a difference of the content in a file that was never DiaCraft's.
//!
//! **The cells a unit alone tells the application how to read**: a pass for the cells that **pass through** a writer as they are held, which gives the unit to the `Value` of a
//! `User` or a `Field` row that holds a text and nothing else ([`Cell::lacks_untyped_string_unit`], [`Sheet::fit_untyped_string_units`]). The application warns of such a cell once for each ("an
//! element in this file contains data that is invalid or inappropriate for the expected type of data"), since no `Type` cell in its row says it is a string; a `Property` row's `Value` is typed by
//! its row's `Type` (104,655 string rows of the sample files say no unit), and **the cells of a text kind carry none in the files of the program that
//! opens them** (`Prop.Format`, `User.Prompt`, `Hyperlink.SubAddress`), so a file that came from another program is not changed in them. A text the files hold
//! in the `Value` of a `User` or `Field` row says `STR` ("A top-level string result holds `U` `STR` in `Field.Value`, `Prop.Value` and `User.Value`"). **A `Field` row whose `Type` cell says
//! the value is no string** (a date, a number, a duration, a currency, a list item: `Type` other than 0) **is typed by it**, as a `Property` row is, and its cached value is its type's to say and not
//! a string's (the field rows of the files hold `U` `DATE` and a date as text): it is left as it is.

use std::sync::Arc;

use crate::alt_text::STRING_UNIT;
use crate::catalogue::cell_info;
use crate::cell::Cell;
use crate::document::Document;
use crate::root_text::came_from_a_vsdx_package;
use crate::shape::{MAX_SHAPE_DEPTH, Shape};
use crate::sheet::{Row, Sheet};
use crate::value::{Reading, ValueKind};
/// from an `.odg`, one read from a `.diacraft` file that holds no VSDX package: [`came_from_a_vsdx_package`]), or came from one whose extended properties name DiaCraft ([`crate::VsdxHeld::names_diacraft`]:
    /// carries `STR` (see the [module](self)).
    /// Whether this cell is **the `Value` of a `User` or a `Field` row** that [lacks](Cell::lacks_string_unit) `STR`: the cells whose unit alone tells the application that the value is a text
    /// (see the [module](self)). A text of a text kind and the `Value` of a `Property` row are not these, and neither is the `Value` of a row whose own `Type` says it is no string (`row`, the row the
    /// cell is in, when the caller has it: a date field's cached value is a date's).
    /// Whether any cell of the sheet [lacks](Cell::lacks_string_unit) `STR`: a read-only pass, so that a caller that asks it before [`Sheet::fit_string_units`] copies only the sheets that need it.
    #[must_use]
    pub fn lacks_string_units(&self) -> bool {
        sheet_lacks_with(self, lacks_any)
    }

    /// Whether any cell of the sheet is the `Value` of a `User` or `Field` row that [lacks](Cell::lacks_untyped_string_unit) `STR` (the read-only pass of [`Sheet::fit_untyped_string_units`]).
    /// Gives `STR` to the cells of the sheet that are the `Value` of a `User` or `Field` row and [lack](Cell::lacks_untyped_string_unit) it, and to no other. → whether any cell was given it.
    /// What needs nothing stays the very allocation it was.
    pub fn fit_untyped_string_units(&mut self) -> bool {
        self.fit_with(lacks_untyped)
    }

    /// [`Sheet::fit_untyped_string_units`], leaving out the texts `held` says (by section and text) are to stay as they are. → whether any cell was given the unit.
mod tests {
    use super::*;
    use crate::cell::FormulaSlot;
    use crate::name::CellName;
    use crate::sheet::{Row, Section};
    use crate::value::Value;
            sheet
                .sections
                .get(section)
                .and_then(|s| s.rows.first())
                .and_then(|r| r.cells.get(name))
                .and_then(|c| c.unit.as_deref().map(str::to_owned))
    fn from_a_package(application: Option<&str>) -> crate::document::Document {
        use crate::package::{Kept, VsdxHeld};
        use crate::raw::{Passthrough, Placed, RawAttrs, RawElement, RawNode};
        let mut doc = crate::document::Document::empty();
        assert!(units_are_ours_to_state(&crate::document::Document::empty()), "a drawing that came from no package");
            from_a_package(Some("Other Writer 9")).vsdx.as_deref().and_then(crate::package::VsdxHeld::application).as_deref(),
            Some("Other Writer 9")
        );
        assert_eq!(from_a_package(None).vsdx.as_deref().and_then(crate::package::VsdxHeld::application), None);
        assert_eq!(from_a_package(Some(&long)).vsdx.as_deref().and_then(crate::package::VsdxHeld::application).map(|n| n.chars().count()), Some(64));
    }
}
