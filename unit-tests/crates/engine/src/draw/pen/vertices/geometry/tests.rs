use super::*;

fn size() -> Size {
    Size::new(4.0, 2.0)
}

#[test]
fn a_line_splits_in_the_middle_and_its_nearest_point_is_the_foot() {
    let (a, b) = (Point::new(0.0, 0.0), Point::new(4.0, 0.0));
    let near = nearest_on(a, &CRow::Line(b), Point::new(1.0, 0.5), size()).unwrap();
    assert!((near.u - 0.25).abs() < 1e-12 && (near.dist - 0.5).abs() < 1e-12);
    let (first, second, at) = split(a, &CRow::Line(b), 0.25, size()).unwrap();
    assert_eq!((first, second), (CRow::Line(Point::new(1.0, 0.0)), CRow::Line(b)));
    assert_eq!(at, Point::new(1.0, 0.0));
    assert!(split(a, &CRow::Line(b), 0.0, size()).is_none() && split(a, &CRow::Line(b), 1.0, size()).is_none());
}

#[test]
fn an_arc_split_in_two_keeps_its_curve_and_its_sweep() {
    let (a, b) = (Point::new(0.0, 0.0), Point::new(2.0, 0.0));
    let arc = CRow::Arc { to: b, bow: 0.5 };
    let whole = circular_arc(a, b, 0.5, size()).unwrap();
    let (first, second, at) = split(a, &arc, 0.5, size()).unwrap();
    let (CRow::Arc { bow: x, .. }, CRow::Arc { bow: y, .. }) = (first, second) else { panic!("two arcs") };
    let parts = [circular_arc(a, at, x, size()).unwrap(), circular_arc(at, b, y, size()).unwrap()];
    assert!((parts[0].sweep + parts[1].sweep - whole.sweep).abs() < 1e-9);
    assert!((parts[0].radius - whole.radius).abs() < 1e-9 && (parts[0].center - whole.center).hypot() < 1e-9);
}

#[test]
fn a_bend_through_a_point_near_the_chord_is_a_line_and_one_far_from_it_an_arc_through_the_point() {
    let (a, b) = (Point::new(0.0, 0.0), Point::new(2.0, 0.0));
    assert_eq!(bend(a, &CRow::Line(b), Point::new(1.0, 0.02), 0.05), Ok(CRow::Line(b)));
    let CRow::EllipticalArc { mid, ratio, angle, .. } = bend(a, &CRow::Line(b), Point::new(1.0, 0.5), 0.05).unwrap() else { panic!("an arc") };
    assert_eq!((mid, ratio, angle), (Point::new(1.0, 0.5), 1.0, 0.0));
    assert!(bend(a, &CRow::Line(a), Point::new(1.0, 0.5), 0.05).is_err());
}

#[test]
fn an_elliptical_arc_follows_its_ends_as_the_whole_figure_would() {
    let row = CRow::EllipticalArc { to: Point::new(2.0, 0.0), mid: Point::new(1.0, 0.5), angle: 0.0, ratio: 2.0 };
    // The chord turns a quarter and doubles: the control point goes with it.
    let CRow::EllipticalArc { mid, angle, to, .. } =
        refit(&row, (Point::new(0.0, 0.0), Point::new(2.0, 0.0)), (Point::new(0.0, 0.0), Point::new(0.0, 4.0)))
    else {
        panic!("an arc")
    };
    assert!((mid - Point::new(-1.0, 2.0)).hypot() < 1e-9 && (angle - std::f64::consts::FRAC_PI_2).abs() < 1e-12 && to == Point::new(0.0, 4.0));
}
