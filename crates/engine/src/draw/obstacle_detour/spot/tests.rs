use super::*;

#[test]
fn a_place_along_a_path_is_at_its_distance_from_the_begin() {
    let path = [(0.0, 0.0), (4.0, 0.0), (4.0, 2.0)];
    assert_eq!(along(&path, 0.0), Some((0.0, 0.0)));
    assert_eq!(along(&path, 3.0), Some((3.0, 0.0)));
    assert_eq!(along(&path, 5.0), Some((4.0, 1.0)));
    assert_eq!(along(&path, 99.0), Some((4.0, 2.0)), "past the end is the end");
    assert_eq!(along(&[], 1.0), None);
}
