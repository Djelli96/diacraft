//! The size class of a line end: one of the six for every number, and never smaller for a longer mark.

use super::nearest_end_size;

#[kani::proof]
#[kani::unwind(8)]
fn every_number_has_one_of_the_six_classes() {
    let wanted: f64 = kani::any();
    let class = nearest_end_size(wanted);
    assert!(class <= 5);
    if !wanted.is_finite() || wanted <= 0.02 {
        assert_eq!(class, 0);
    }
    if wanted.is_finite() && (0.125..=1.0e6).contains(&wanted) {
        assert_eq!(class, 5);
    }
    kani::cover!(class == 3, "a class between");
}

#[kani::proof]
#[kani::unwind(8)]
fn a_longer_mark_has_no_smaller_class() {
    let (shorter, longer): (f64, f64) = (kani::any(), kani::any());
    kani::assume((0.0..=1.0).contains(&shorter) && (0.0..=1.0).contains(&longer) && shorter <= longer);
    let (first, second) = (nearest_end_size(shorter), nearest_end_size(longer));
    assert!(first <= second);
    kani::cover!(first < second, "two classes");
}
