//! The corner radius of a rounded rectangle or diamond.
//!
//! The side is any `f64` here. The reader refuses a negative or non-finite width or height before this, so only `side >= 0`
//! reaches `radius_on` from a file.
use super::*;

/// `radius_on` for **every** side, roundness type and value: a radius only for types 1, 2 and 3. For a side of 0 or more the
/// radius lies between 0 and a quarter of the side: types 1 and 2 take that quarter, type 3 the quarter or its own `value`
/// (32 when the value is left out, negative or not finite), whichever is smaller.
#[kani::proof]
fn a_corner_radius_is_at_most_a_quarter_of_the_side() {
    let side: f64 = kani::any();
    let kind: f64 = kani::any();
    let value: Option<f64> = kani::any();
    let r = radius_on(side, kind, value);
    let typed = kind == 1.0 || kind == 2.0 || kind == 3.0;
    assert_eq!(r.is_some(), typed);
    if side >= 0.0
        && let Some(r) = r
    {
        let quarter = side / 4.0;
        assert!(r >= 0.0 && r <= quarter);
        if kind == 3.0 {
            let fixed = match value {
                Some(v) if v.is_finite() && v >= 0.0 => v,
                _ => 32.0,
            };
            assert!(r <= fixed);
            assert!(r == quarter || r == fixed);
        } else {
            assert!(r == quarter);
        }
    }
    kani::cover!((kind == 3.0) & value.is_none() & (side > 128.0) & (r == Some(32.0)), "the adaptive radius");
    let own = value.is_some_and(|v| (v >= 0.0) & (v < side / 4.0));
    kani::cover!((kind == 3.0) & own & (r == value), "the file's own radius");
    kani::cover!((kind == 1.0) & (side > 0.0) & (r == Some(side / 4.0)), "a quarter of the side");
}
