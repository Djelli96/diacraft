use super::*;

use crate::{CellAddress, EvalCtx};
use diacraft_doc::{CellAddr, Owner, RowKey, ShapeRef, SheetRef};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

fn eval(formula: &str) -> Value {
    let shape = ShapeBuilder::new(1).row_formula("User", None, RowKey::name("Probe"), "Value", formula, "0");
    let doc = DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build();
    let address = CellAddress::new(SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0)), CellAddr::in_row("User", None, RowKey::name("Probe"), "Value"));
    let mut ctx = EvalCtx::default();
    Evaluator::new(&doc, &mut ctx).evaluate(&address)
}

#[test]
fn left_of_a_length_in_millimetres_reads_the_whole_number() {
    assert_eq!(eval("LEFT(55 mm,2)"), Value::text("55"));
}

#[test]
fn a_length_in_millimetres_joined_to_text_has_no_noise() {
    assert_eq!(eval(r#""x"&55 mm"#), Value::text("x55MM"));
}

#[test]
fn a_length_in_centimetres_joined_to_text_has_no_noise() {
    assert_eq!(eval(r#""x"&2.54 cm"#), Value::text("x2.54CM"));
}

#[test]
fn ten_millimetres_joined_to_text_has_no_noise() {
    assert_eq!(eval(r#""x"&10 mm"#), Value::text("x10MM"));
}

#[test]
fn an_angle_in_degrees_joined_to_text_has_no_noise() {
    assert_eq!(eval(r#""x"&45 deg"#), Value::text("x45DEG"));
}

#[test]
fn a_plain_fraction_joined_to_text_keeps_sixteen_digits() {
    assert_eq!(eval(r#""x"&(1/3)"#), Value::text("x0.3333333333333333"));
}

#[test]
fn whole_millimetres_and_degrees_read_as_whole_numbers() {
    let locale = Locale::EN_US;
    for n in 1..=1000 {
        let text = number_to_text(Quantity::from_value(f64::from(n), Unit::Millimetre), locale);
        assert_eq!(text, format!("{n}MM"));
    }
    for n in 1..=360 {
        let text = number_to_text(Quantity::from_value(f64::from(n), Unit::Degree), locale);
        assert_eq!(text, format!("{n}DEG"));
    }
}
