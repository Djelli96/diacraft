use super::*;

#[test]
fn a_cell_of_a_row_selected_as_a_row_is_its_row_and_nothing_else_changes() {
    let cell = Sel::Cell { section: "Prop".to_owned(), row: Some(diacraft_engine::doc::RowKey::name("Cost")), cell: "Value".to_owned() };
    assert_eq!(as_row(cell), Sel::Row { section: "Prop".to_owned(), row: diacraft_engine::doc::RowKey::name("Cost") });
    let group = Sel::Cell { section: "Shape Transform".to_owned(), row: None, cell: "Width".to_owned() };
    assert_eq!(as_row(group.clone()), group);
    let header = Sel::Header { section: "A".to_owned() };
    assert_eq!(as_row(header.clone()), header);
}

#[test]
fn a_commit_moves_by_the_direction_it_names_and_stay_moves_nowhere() {
    assert_eq!(Then::Down.dir(), Some(Dir::Down));
    assert_eq!(Then::Up.dir(), Some(Dir::Up));
    assert_eq!(Then::Left.dir(), Some(Dir::Left));
    assert_eq!(Then::Right.dir(), Some(Dir::Right));
    assert_eq!(Then::Stay.dir(), None);
}
