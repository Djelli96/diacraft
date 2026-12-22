use super::{PHASE_BAND_INCHES, band_of};

#[test]
fn a_held_number_that_is_not_finite_is_no_band_at_any_scale() {
    // Kani's counterexample: at k = f64::MAX / 2 four inches of paper are an infinity of drawing units, and a held infinity was within the limits.
    for k in [f64::MAX / 2.0, 6.497_984e307, 96.0, 1.0] {
        for held in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
            let band = band_of(Some(held), k);
            assert_eq!(band.to_bits(), (PHASE_BAND_INCHES * k).to_bits(), "{held} {k}");
            assert!(band.is_finite(), "{held} {k}");
        }
    }
    // A held band within the limits is kept, and one past them is not, as before.
    assert_eq!((band_of(Some(1.0), 1.0), band_of(Some(5.0), 1.0), band_of(None, 2.0)), (1.0, PHASE_BAND_INCHES, 2.0 * PHASE_BAND_INCHES));
}
