use super::build::{boxed, nudge_at, page, shift};
use super::plenty;
use crate::draw::read::Reader;
    for at in 0..doc.page(1).map_or(0, |p| p.shapes.len()) {
        let sheet = SheetRef::Shape(ShapeRef { owner: Owner::Page(1), path: vec![u32::try_from(at).unwrap_or(0)] });
        for name in ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY", "Angle", "ObjType"].iter().cycle().take(40) {
            sum += reader.number(&sheet, name);
}

fn boxes(n: u32) -> Document {
    page((1..=n).map(|k| boxed(k, (f64::from(k % 200) * 3.0, f64::from(k / 200) * 3.0, 1.0, 1.0)).cell("ObjType", "1")).collect(), Vec::new())
}

#[test]
fn the_first_read_a_second_put_right_and_an_edit_of_every_shape_beside_the_yardstick() {
    let mut doc = boxes(10_000);
    let plain = yardstick(&doc);
fn a_page_of_30000_shapes_costs_no_more_than_the_cap_and_the_compares() {
    let ten = boxes(10_000);
    let thirty = boxes(30_000);
    let mut next = thirty.clone();
    shift(&mut next, 77, 0.0, 0.25);
fn a_put_right_with_one_step_left_for_a_wide_group_costs_a_fraction_of_reading_it() {
    let members: Vec<_> = (1..=10_000u32).map(|k| super::build::placeable(100_000 + k, (f64::from(k % 100), f64::from(k / 100), 0.5, 0.5))).collect();
    let doc = page(vec![super::build::group(1, (0.0, 0.0, 100.0, 100.0), "8", members)], Vec::new());
fn a_page_of_10000_shapes_and_10000_connectors_and_deep_groups_beside_the_yardstick() {
    let mut doc = super::counted::big();
    let plain = yardstick(&doc);
    // 150 nested groups, and one of 20,000 members.
    let mut inner = super::build::placeable(1_000, (0.0, 0.0, 1.0, 1.0));
    for level in 0..150u32 {
        inner = super::build::group(900 - level, (0.0, 0.0, 4.0, 4.0), "8", vec![inner]);
    }
    let deep = page(vec![inner], Vec::new());
    let members: Vec<_> = (1..=20_000u32).map(|k| super::build::placeable(100_000 + k, (f64::from(k % 100), f64::from(k / 100), 0.5, 0.5))).collect();
    let wide = page(vec![super::build::group(1, (0.0, 0.0, 100.0, 200.0), "8", members)], Vec::new());
