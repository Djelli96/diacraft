use super::*;

#[test]
fn the_pane_has_the_spec_numbers_at_each_scale() {
    let (one, quarter) = (at(1.0), at(1.25));
    assert_eq!((one.left, one.width, one.titles, one.strip), (3.0, 258.0, 120.0, 55.0));
    // 4, 328 and 67 pixels, and the title area still 120 pixels.
    assert!((quarter.left * 1.25 - 4.0).abs() < 1.0e-4 && (quarter.width * 1.25 - 328.0).abs() < 1.0e-4);
    assert!((quarter.strip * 1.25 - 67.0).abs() < 1.0e-4 && (quarter.titles * 1.25 - 120.0).abs() < 1.0e-4);
    assert!((quarter.search.0 * 1.25 - 315.0).abs() < 1.0e-4 && (quarter.search.1 * 1.25 - 32.0).abs() < 1.0e-4);
    // Every other scale keeps the 100% numbers.
    for ppp in [0.75, 1.5, 1.75, 2.0] {
        assert_eq!(at(ppp), one, "{ppp}");
    }
}

#[test]
fn a_narrow_window_narrows_the_pane_and_a_wide_one_lets_it_reach_554_points() {
    let one = at(1.0);
    assert_eq!(one.starting_width(1280.0), 258.0);
    assert_eq!(one.starting_width(900.0), 258.0);
    assert!(one.starting_width(480.0) < 258.0);
    assert_eq!(one.starting_width(200.0), MIN_WIDTH);
    assert!(Metrics::widest(1280.0) >= 554.0 && Metrics::widest(1160.0) == MAX_WIDTH);
    assert!((Metrics::widest(480.0) - 163.2).abs() < 1.0e-3);
    assert!((Metrics::widest(900.0) - 306.0).abs() < 1.0e-3);
    assert_eq!(Metrics::widest(100.0), MIN_WIDTH);
    assert_eq!(Metrics::widest(4000.0), MAX_WIDTH);
    assert!(one.search_inset() > 6.0 && at(1.25).search_inset() > 5.0);
}
