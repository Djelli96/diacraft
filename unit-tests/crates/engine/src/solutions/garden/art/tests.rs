use super::*;

#[test]
fn a_ring_is_closed_and_in_the_box() {
    let mut path = BezPath::new();
    path.move_to((1.0, 1.0));
    path.line_to((3.0, 1.0));
    path.line_to((2.0, 3.0));
    path.close_path();
    let rings = rings_of(&path, 0.001, (1.0, 1.0), 2.0);
    assert_eq!(rings, vec![vec![(0.0, 0.0), (1.0, 0.0), (0.5, 1.0), (0.0, 0.0)]]);
}

#[test]
fn a_path_that_holds_no_number_draws_no_ring() {
    let mut path = BezPath::new();
    path.move_to((0.0, 0.0));
    path.line_to((f64::NAN, 1.0));
    path.line_to((1.0, 1.0));
    assert!(rings_of(&path, 0.001, (0.0, 0.0), 1.0).is_empty());
}

#[test]
fn a_member_past_the_most_points_is_thinned_to_them() {
    let ring: Vec<(f64, f64)> = (0..10_000).map(|i| (f64::from(i) / 10_000.0, 0.5)).collect();
    let many = vec![ring.clone(), ring];
    let kept = thinned(many);
    let total: usize = kept.iter().map(Vec::len).sum();
    assert!(total <= MAX_MEMBER_POINTS && total > MAX_MEMBER_POINTS / 3, "{total}");
    assert_eq!(kept[0].last().copied(), Some((0.9999, 0.5)), "the last point is kept");
}

#[test]
fn rings_that_are_all_ends_stop_at_the_most_points() {
    let triangle = vec![(0.0, 0.0), (1.0, 0.0), (0.5, 1.0), (0.0, 0.0)];
    let kept = thinned(vec![triangle; 3_000]);
    assert!(kept.iter().map(Vec::len).sum::<usize>() <= MAX_MEMBER_POINTS);
}
