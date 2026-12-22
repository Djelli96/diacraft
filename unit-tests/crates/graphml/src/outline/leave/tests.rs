use super::{CORNER_RADIUS, Outline};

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
const SIZE: (f64, f64) = (72.0, 36.0);

#[track_caller]
fn near(found: Option<(f64, f64)>, wanted: (f64, f64)) {
    let found = found.unwrap_or_else(|| panic!("the line does not leave"));
    assert!((found.0 - wanted.0).abs() < 1e-6 && (found.1 - wanted.1).abs() < 1e-6, "{found:?} and not {wanted:?}");
}

#[test]
fn a_line_from_the_middle_leaves_through_the_side_it_goes_to() {
    let right = (500.0, 0.0);
    near(Outline::Box.leave(SIZE, (0.0, 0.0), right), (36.0, 0.0));
    near(Outline::Rounded.leave(SIZE, (0.0, 0.0), right), (36.0, 0.0));
    near(Outline::Ellipse.leave(SIZE, (0.0, 0.0), right), (36.0, 0.0));
    near(Outline::Diamond.leave(SIZE, (0.0, 0.0), right), (36.0, 0.0));
    near(Outline::Diamond.leave(SIZE, (0.0, 0.0), (360.0, 180.0)), (18.0, 9.0));
    near(Outline::Triangle.leave(SIZE, (0.0, 0.0), right), (18.0, 0.0));
    near(Outline::Ellipse.leave((72.0, 72.0), (0.0, 0.0), (-300.0, 400.0)), (-21.6, 28.8));
    near(Outline::Box.leave(SIZE, (0.0, 0.0), (0.0, -18.0)), (0.0, -18.0));
}

#[test]
fn a_port_on_the_outline_is_left_there_or_where_the_line_comes_out_again() {
    for outline in [Outline::Box, Outline::Diamond, Outline::Ellipse, Outline::Rounded] {
        near(outline.leave(SIZE, (36.0, 0.0), (90.0, 0.0)), (36.0, 0.0));
        near(outline.leave(SIZE, (-36.0, 0.0), (90.0, 0.0)), (36.0, 0.0));
    }
}

#[test]
fn a_line_that_starts_outside_or_ends_inside_does_not_leave() {
    for outline in ALL {
        assert_eq!(outline.leave(SIZE, (37.0, 0.0), (90.0, 0.0)), None, "{outline:?}");
        assert_eq!(outline.leave(SIZE, (-90.0, 0.0), (90.0, 0.0)), None, "{outline:?}");
        assert_eq!(outline.leave(SIZE, (0.0, 0.0), (1.0, 1.0)), None, "{outline:?}");
        assert_eq!(outline.leave(SIZE, (0.0, 0.0), (0.0, 0.0)), None, "{outline:?}");
    }
    assert_eq!(Outline::Diamond.leave(SIZE, (30.0, 15.0), (90.0, 15.0)), None, "in the corner of the box beside the diamond");
}

#[test]
fn the_corner_of_a_rounded_box_is_left_on_its_arc() {
    let (x, y) = Outline::Rounded.leave((40.0, 40.0), (0.0, 0.0), (100.0, 100.0)).unwrap();
    let wanted = 20.0 - CORNER_RADIUS + CORNER_RADIUS / 2.0_f64.sqrt();
    assert!((x - wanted).abs() < 1e-6 && (y - wanted).abs() < 1e-6, "{x} {y}");
    let (x, _) = Outline::Rounded.leave((4.0, 4.0), (0.0, 0.0), (100.0, 0.0)).unwrap();
    assert!((x - 2.0).abs() < 1e-6, "a box smaller than its corners is a circle");
}

#[test]
fn an_arrow_is_left_where_its_shaft_ends_and_not_where_its_head_does() {
    // From the shaft straight up: through the top of the shaft at 0.75 of the height.
    near(Outline::ArrowRight.leave((100.0, 100.0), (-30.0, 0.0), (-30.0, 90.0)), (-30.0, 25.0));
    near(Outline::ArrowLeft.leave((100.0, 100.0), (30.0, 0.0), (30.0, 90.0)), (30.0, 25.0));
    near(Outline::ArrowRight.leave((100.0, 100.0), (20.0, 0.0), (20.0, 90.0)), (20.0, 37.5));
}

/// From any place inside, the line comes to a place that is on the outline: a step before it is inside and a step after it is not.
#[test]
fn whichever_way_a_line_goes_it_leaves_on_the_outline() {
    for outline in ALL {
        for start in [(0.0, 0.0), (3.0, -4.0)] {
            for degrees in (0..360).step_by(7) {
                let way = f64::from(degrees).to_radians().sin_cos();
                let at = outline.leave(SIZE, start, (start.0 + way.1 * 500.0, start.1 + way.0 * 500.0));
                let (x, y) = at.unwrap_or_else(|| panic!("{outline:?} from {start:?} at {degrees}"));
                let step = |by: f64| (x + way.1 * by, y + way.0 * by);
                let is_inside = |p: (f64, f64)| outline.leave(SIZE, p, (p.0 + 1_000.0, p.1 + 777.0)).is_some();
                assert!(is_inside(step(-1e-3)), "{outline:?} at {degrees}: inside before {x},{y}");
                assert!(!is_inside(step(1e-3)), "{outline:?} at {degrees}: outside after {x},{y}");
            }
        }
    }
}
