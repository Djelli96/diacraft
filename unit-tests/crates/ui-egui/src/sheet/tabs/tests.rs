use super::*;

#[test]
fn tabs_are_as_wide_as_their_titles_between_the_bounds_and_narrower_when_the_strip_lacks_room() {
    assert_eq!(tab_widths(&[50.0, 150.0, 400.0], 1000.0), [TAB_MIN_W, 150.0, TAB_MAX_W]);
    // Three tabs of 220 in a strip of 450: each 150.
    assert_eq!(tab_widths(&[300.0, 300.0, 300.0], 450.0), [150.0, 150.0, 150.0]);
    // More tabs than the strip holds at their least: each the least, and the strip scrolls.
    assert_eq!(tab_widths(&[300.0; 10], 300.0), [TAB_MIN_W; 10]);
    assert_eq!(tab_widths(&[], 100.0), Vec::<f32>::new());
    for odd in [f32::NAN, f32::INFINITY, -5.0, 0.0] {
        let w = tab_widths(&[120.0, 120.0], odd);
        assert!(w.iter().all(|w| w.is_finite() && (TAB_MIN_W..=TAB_MAX_W).contains(w)), "{odd}: {w:?}");
    }
    // Never two tabs over one another: the sum of the widths and gaps is what the content holds.
    let w = tab_widths(&[200.0, 200.0, 200.0], 400.0);
    assert!(w.iter().all(|w| *w >= TAB_MIN_W));
}
