//! A master's icon when the master cannot be read from the stencil.

use super::*;

/// An entry of a master that the stencil does not hold.
fn entry_of_a_master_that_is_not_there() -> MasterEntry {
    MasterEntry {
        position: 3,
        id: 1,
        name: "Gone".to_owned(),
        width: 1.0,
        height: 1.0,
        connection_points: 0,
        one_d: false,
        hidden: false,
        top_shapes: 0,
        icon: IconState::None,
        part: false,
    }
}

#[test]
fn a_master_that_cannot_be_read_has_an_icon_that_cannot_be_read_and_not_no_icon() {
    let stencil = OpenedStencil::new("file-1".to_owned(), "Empty".to_owned(), None, 0, ModelCost::default(), Document::empty());
    let said = stencil.icon_bytes(&entry_of_a_master_that_is_not_there()).err();
    assert_eq!(said, Some(IconError::Problem(IconProblem::MasterNotRead)));
    assert!(IconProblem::MasterNotRead.words().contains("could not be read"));
}
