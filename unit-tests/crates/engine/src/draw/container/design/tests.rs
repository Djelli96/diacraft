use super::*;

#[test]
fn a_field_reads_its_own_cells_when_a_reference_has_no_sheet_before_it() {
    for own in ["Width", "Prop.Cost", "ROUND(Height*2,1)", "User.x+1", "NOW()+Width", "not a formula ("] {
        assert!(reads_own_cell(own), "{own}");
    }
    for other in ["NOW()", "PAGENUMBER()", "Sheet.4!Width", "ThePage!PageWidth", "TheDoc!User.x", "\"Width\""] {
        assert!(!reads_own_cell(other), "{other}");
    }
}

#[test]
fn a_heading_side_follows_the_looks_own_side_and_keeps_a_chosen_one() {
    let left = designs::find("reed-sleeve");
    let top = designs::find("marsh-header");
    assert_eq!(side_after(Side::Top, None, left), Side::Left);
    assert_eq!(side_after(Side::Left, left, None), Side::Top);
    assert_eq!(side_after(Side::Left, left, top), Side::Top);
    assert_eq!(side_after(Side::Bottom, None, left), Side::Bottom);
    assert_eq!(side_after(Side::Right, left, top), Side::Right);
    assert_eq!(side_after(Side::Top, left, top), Side::Top);
    assert_eq!(side_after(Side::Top, None, None), Side::Top);
}
