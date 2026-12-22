//! `*` and `/` rank alike and run left to right, so a number with a unit that follows a division binds to
//! the division and the product takes the quotient: `Width/1 in*12` with a Width of 4 inches is `(4 in/1 in)*12`, 48.

#[test]
fn a_cell_the_catalogue_lists_is_named_in_any_letter_case() {
    check_table_on(
        |s| s.cell_u("Width", "4", "IN").cell_u("Height", "3", "IN").cell_u("PinX", "2", "IN"),
    );
}

/// A shape 4 inches wide.
fn four_inches(s: diacraft_testkit::build::ShapeBuilder) -> diacraft_testkit::build::ShapeBuilder {
    s.cell_u("Width", "4", "IN")
}

#[test]
fn a_length_over_a_length_with_a_unit_is_a_plain_number_that_a_product_goes_on_with() {
