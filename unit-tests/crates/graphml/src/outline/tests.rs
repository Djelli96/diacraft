use super::Outline;

const ALL: [Outline; 12] = [
    Outline::Box,
    Outline::Rounded,
    Outline::Ellipse,
    Outline::Diamond,
    Outline::Triangle,
    Outline::Trapezoid,
    Outline::TrapezoidDown,
    Outline::Parallelogram,
    Outline::Hexagon,
    Outline::Octagon,
    Outline::ArrowRight,
    Outline::ArrowLeft,
];

/// Twice the area of the outline, positive when its inside is on the left of the way round.
fn twice_area(outline: Outline) -> f64 {
    let corners = outline.corners();
    corners.iter().zip(corners.iter().cycle().skip(1)).map(|(a, b)| a.0 * b.1 - b.0 * a.1).sum()
}

#[test]
fn every_outline_fills_its_box_and_goes_round_with_its_inside_on_the_left() {
    for outline in ALL {
        let corners = outline.corners();
        if outline == Outline::Ellipse {
            assert!(corners.is_empty());
            continue;
        }
        for axis in [|p: &(f64, f64)| p.0, |p: &(f64, f64)| p.1] {
            let (low, high) = corners.iter().map(axis).fold((1.0_f64, 0.0_f64), |(low, high), at| (low.min(at), high.max(at)));
            assert_eq!((low, high), (0.0, 1.0), "{outline:?}");
        }
        assert!(twice_area(outline) > 0.5, "{outline:?}: {}", twice_area(outline));
    }
}

#[test]
fn the_top_of_a_trapezoid_is_half_its_base_and_a_triangle_points_up() {
    let wide = |outline: Outline, y: f64| {
        let at: Vec<f64> = outline.corners().iter().filter(|p| p.1 == y).map(|p| p.0).collect();
        at.iter().copied().fold(0.0, f64::max) - at.iter().copied().fold(1.0, f64::min)
    };
    assert_eq!((wide(Outline::Trapezoid, 0.0), wide(Outline::Trapezoid, 1.0)), (1.0, 0.5));
    assert_eq!((wide(Outline::TrapezoidDown, 0.0), wide(Outline::TrapezoidDown, 1.0)), (0.5, 1.0));
    assert_eq!((wide(Outline::Triangle, 0.0), wide(Outline::Triangle, 1.0)), (1.0, 0.0));
}

#[test]
fn a_kind_with_no_outline_of_its_own_is_the_box_and_is_no_exact_one() {
    for kind in ["star5", "blob", "", "rectangle3d"] {
        assert_eq!(Outline::of(kind), (Outline::Box, false), "{kind}");
    }
    assert_eq!(Outline::of("trapezoid2"), (Outline::TrapezoidDown, true));
}
