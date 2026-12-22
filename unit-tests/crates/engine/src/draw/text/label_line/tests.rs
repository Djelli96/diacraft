use super::*;

#[test]
fn the_distance_from_a_line_is_taken_modulo_180() {
    for (rotation, direction, expected) in
        [(-50.0, 127.7757, 2.2243), (130.0, -52.2243, 2.2243), (310.0, 127.7757, 2.2243), (177.0, 0.0, 3.0), (-3.0, 0.0, 3.0), (45.0, 90.0, 45.0)]
    {
        assert!((distance(rotation, direction) - expected).abs() < 1e-9, "{rotation} {direction}");
    }
}

#[test]
fn a_share_is_written_to_nine_places() {
    assert_eq!(format!("{}", rounded((-0.0709 + 1.0) / 2.0)), "0.46455");
    assert_eq!(format!("{}", rounded(1.0 - 0.46455)), "0.53545");
}
