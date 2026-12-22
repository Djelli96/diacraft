use super::*;

#[test]
fn the_list_is_at_least_a_row_and_leaves_the_gallery_room() {
    assert_eq!(list_height(120.0, 24.0, 600.0), 120.0);
    assert_eq!(list_height(10.0, 24.0, 600.0), 24.0);
    assert_eq!(list_height(900.0, 24.0, 600.0), 504.0);
    assert_eq!(list_height(120.0, 24.0, 50.0), 24.0, "a very short window keeps a row");
    assert_eq!(list_height(f32::NAN, 24.0, 600.0), 24.0);
}

#[test]
fn a_row_let_go_takes_the_place_after_the_middles_above_it() {
    let others = [100.0, 124.0, 148.0];
    assert_eq!(drop_place(&others, 90.0), 0);
    assert_eq!(drop_place(&others, 101.0), 1);
    assert_eq!(drop_place(&others, 200.0), 3);
    assert_eq!(drop_place(&[], 5.0), 0);
}
