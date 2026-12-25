use super::*;
use crate::write::paragraphs::runs::{Rows, fixtures::no_palette, owned};
use diacraft_doc::{Section, Sheet};

fn names(groups: Groups) -> Vec<&'static str> {
    groups.iter().map(|(id, _)| *id).collect()
}

/// Every group has a bit of its own and attributes that its presence is known by.
#[test]
fn a_set_holds_the_groups_it_is_made_of() {
    assert_eq!(names(Groups::NONE), Vec::<&str>::new());
    assert_eq!(names(Groups::that(|_| true)), GROUPS.map(|(id, _)| id));
    assert_eq!(names(Groups::that(|id| matches!(id, "Pos" | "Size" | "LangComplex"))), ["Size", "Pos", "LangComplex"]);
    assert!(GROUPS.iter().all(|(id, cells)| !owned(id).is_empty() && !cells.is_empty()));
}

#[test]
fn what_is_left_of_a_set_is_what_another_does_not_hold() {
    let some = Groups::that(|id| matches!(id, "Size" | "Style"));
    assert_eq!(names(some.without(Groups::that(|id| id == "Size"))), ["Style"]);
    assert!(some.without(Groups::that(|_| true)).is_empty() && !some.without(Groups::NONE).is_empty());
}

/// A row holds the groups its cells write: a `Style` says the underline as well as the weight.
#[test]
fn the_groups_of_a_row_are_those_its_cells_write() {
    let mut row = Row { ix: Some(0), ..Row::default() };
    row.cells.insert(CellName::new("Style"), Cell::number(1.0));
    row.cells.insert(CellName::new("Case"), Cell::number(0.0));
    let mut section = Section::new("Character", None);
    section.rows.push(Arc::new(row));
    let sheet = Sheet { sections: vec![Arc::new(section)], ..Sheet::default() };
    let props = Rows::of(&sheet, false, &no_palette, &mut 0).props(0).expect("cells the writer writes");
    assert_eq!(names(Groups::of(props.as_deref())), ["Style", "Underline", "Case"]);
    assert!(Groups::of(None).is_empty());
}
