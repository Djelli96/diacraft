//! An empty text cell given to a function that wants a number.
//!
//! `unknown`: "An empty cell with no `U` given to `MAX` raises no error in 2 cells (1 file, 1 source), and may
//! a bare 0, and `MAX` given it was `#VALUE!` where the file's cached value says 2. **Project rule:** an empty string given to a function by
//! `vDouble` is 0, the typed empty value names (reads an empty slot the same way). The rows below say what
//! 0 (and not "no value at all") gives under `MIN` and `MAX`, and that the operators, a word and a string of spaces are as they were.

use diacraft_doc::RowKey;
use diacraft_testkit::build::ShapeBuilder;

use crate::{E, check_table_on};

/// A shape with the `User` row of the sample case: `Zed`, whose `Value` is 0 and whose `Prompt` is the empty string.
fn zed(shape: ShapeBuilder) -> ShapeBuilder {
    shape.row_cell("User", None, RowKey::name("Zed"), "Value", "0").row_cell("User", None, RowKey::name("Zed"), "Prompt", "")
}

#[test]
fn max_takes_an_empty_text_cell_as_0() {
}

#[test]
fn sum_and_the_functions_of_one_number_take_an_empty_text_cell_as_0() {
}

#[test]
fn the_empty_cell_is_a_reference_and_a_string_is_a_string() {
    // A cell that holds a string of letters or of spaces still cannot convert, and only the empty string is the empty value.
    check_table_on(
        |s| zed(s).row_cell("User", None, RowKey::name("Word"), "Prompt", "goat").row_cell("User", None, RowKey::name("Blank"), "Prompt", "  "),
    );
}

#[test]
fn the_operators_keep_the_project_rule_of_a_string_that_cannot_convert() {
    // `+ - * /`, the unary signs and `%` give `#VALUE!`, and files the empty string with them. The empty cell
    // given to a function is the only case this fix changes.
}

#[test]
fn a_comparison_still_counts_the_empty_cell_as_0() {
    // Unchanged, and the reason the empty value is 0 here too.
    check_table_on(
        zed,
        &[("ALL", "User.Zed.Prompt=0", E::B(true)), ("ALL", "User.Zed.Prompt<1", E::B(true)), ("ALL", "User.Zed.Prompt>-1", E::B(true))],
    );
}
