use super::*;

#[test]
fn the_window_opens_eight_lines_high_and_is_between_three_lines_and_half_the_band() {
    assert_eq!(below_sizes(800.0), (224.0, 114.0, 400.0));
    // A short band: what it opens at is held to half of it, and never under three lines.
    assert_eq!(below_sizes(300.0), (150.0, 114.0, 150.0));
    assert_eq!(below_sizes(100.0), (114.0, 114.0, 114.0));
    for odd in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -4.0, 0.0] {
        let (first, least, most) = below_sizes(odd);
        assert!(first.is_finite() && least <= first && first <= most, "{odd}: {first} {least} {most}");
    }
}
