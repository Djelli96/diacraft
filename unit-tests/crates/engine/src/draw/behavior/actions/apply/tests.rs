use super::*;
use diacraft_doc::{Cell, CellAddr, RowKey};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

#[test]
fn an_actions_section_past_the_cap_is_refused_not_read_as_no_section() {
    let mut shape = ShapeBuilder::new(1);
    for i in 0..=crate::draw::actions::MAX_ACTIONS {
        let name = format!("R{i}");
        shape = shape.set(CellAddr::in_row("Actions", None, RowKey::name(&name), "Action"), Cell::constant(diacraft_doc::Value::from_text("0")));
    }
    let doc = DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build();
    let refused = match check(&doc, On { page: 1, id: 1 }, "R0", true, &mut Vec::new()) {
        Ok(()) => panic!("an Actions section past the cap was read as no section"),
        Err(problem) => problem,
    };
    assert!(refused.message.contains("256"), "{}", refused.message);
}
