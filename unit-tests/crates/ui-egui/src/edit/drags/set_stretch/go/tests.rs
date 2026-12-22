use super::*;

fn stretch() -> Stretch {
    Stretch { lo: (0.0, 0.0), nlo: (1.0, 1.0), s: (2.0, 3.0) }
}

/// A shape not turned is stretched by the lengths of the page's axes about its middle, which goes where the stretch puts it; a quarter turn swaps the two.
#[test]
fn a_shape_is_scaled_along_its_own_axes_about_a_middle_the_stretch_carries() {
    let (from, to) = ((1.0, 1.0), stretch().map((1.0, 1.0)));
    assert_eq!(to, (3.0, 4.0));
    let flat = Go::Sized { from, to, radians: 0.0, fx: 2.0, fy: 3.0 };
    let moved = flat.point(&stretch(), (2.0, 1.5));
    assert!((moved.0 - 5.0).abs() < 1.0e-12 && (moved.1 - 5.5).abs() < 1.0e-12, "{moved:?}");
    // Turned a quarter, its own x is the page's y: the factor of its own width scales the page's y.
    let quarter = Go::Sized { from, to, radians: std::f64::consts::FRAC_PI_2, fx: 3.0, fy: 2.0 };
    let moved = quarter.point(&stretch(), (2.0, 1.5));
    assert!((moved.0 - 5.0).abs() < 1.0e-12 && (moved.1 - 5.5).abs() < 1.0e-12, "{moved:?}");
    assert_eq!(Go::Stays.point(&stretch(), (2.0, 1.5)), (2.0, 1.5));
    assert_eq!(Go::Carried.point(&stretch(), (2.0, 1.5)), (5.0, 5.5));
}
