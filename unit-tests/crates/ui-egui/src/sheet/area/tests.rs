use super::*;

#[test]
fn beside_is_shown_as_below_in_a_band_narrower_than_640_points() {
    assert_eq!(dock_for(Dock::Beside, 639.0), Dock::Below);
    assert_eq!(dock_for(Dock::Beside, 640.0), Dock::Beside);
    assert_eq!(dock_for(Dock::Below, 100.0), Dock::Below);
    assert_eq!(dock_for(Dock::Fill, 100.0), Dock::Fill, "Fill is Fill at any width");
    assert_eq!(dock_for(Dock::Beside, f32::NAN), Dock::Beside, "no number is no reason to move it");
}

#[test]
fn the_sheet_opens_at_45_percent_of_the_band_with_160_points_at_least_and_the_drawing_keeping_120() {
    let (first, most) = below_sizes(800.0);
    assert_eq!(first, 360.0);
    assert!(most >= first && 800.0 - most >= DRAWING_MIN, "{first} {most}");
    // A short band: the least the sheet is.
    assert_eq!(below_sizes(300.0).0, SHEET_MIN);
    assert!(below_sizes(300.0).1 >= SHEET_MIN);
    // Never less than the least, for any input.
    for odd in [f32::NAN, f32::INFINITY, -4.0, 0.0] {
        let (first, most) = below_sizes(odd);
        assert!(first >= SHEET_MIN && most >= first && first.is_finite() && most.is_finite(), "{odd}: {first} {most}");
        let (first, most) = beside_sizes(odd);
        assert!(first >= 320.0 && most >= first && first.is_finite() && most.is_finite(), "{odd}: {first} {most}");
    }
    let (first, most) = beside_sizes(1000.0);
    assert_eq!(first, 450.0);
    assert!(1000.0 - most >= 240.0 - f32::EPSILON, "the drawing keeps room beside it: {most}");
}
