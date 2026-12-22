use super::*;

fn pt(x: f64, y: f64) -> Pt {
    Pt { x, y }
}

#[test]
fn a_pair_leaves_by_the_fixed_side_arrives_by_the_fixed_side_and_otherwise_turns_after_the_leg_before() {
    // Free: level first, then after an upright leg, level again.
    let r = right_angle(&[pt(0.0, 0.0), pt(100.0, 50.0), pt(200.0, 100.0)], None, None, false);
    assert_eq!(r, [pt(0.0, 0.0), pt(100.0, 0.0), pt(100.0, 50.0), pt(200.0, 50.0), pt(200.0, 100.0)]);
    // Upright first.
    let r = right_angle(&[pt(0.0, 0.0), pt(100.0, 50.0)], None, None, true);
    assert_eq!(r, [pt(0.0, 0.0), pt(0.0, 50.0), pt(100.0, 50.0)]);
    // Leaving a top side, and arriving at a top side (the last leg upright: level first).
    let r = right_angle(&[pt(0.0, 100.0), pt(100.0, 0.0)], Some(Axis::Upright), None, false);
    assert_eq!(r, [pt(0.0, 100.0), pt(0.0, 0.0), pt(100.0, 0.0)]);
    let r = right_angle(&[pt(0.0, 0.0), pt(100.0, 100.0)], None, Some(Axis::Upright), false);
    assert_eq!(r, [pt(0.0, 0.0), pt(100.0, 0.0), pt(100.0, 100.0)]);
    // Two points on one line are one leg, and the waypoint stays a point.
    let r = right_angle(&[pt(0.0, 0.0), pt(100.0, 0.0), pt(300.0, 0.0)], None, None, false);
    assert_eq!(r, [pt(0.0, 0.0), pt(100.0, 0.0), pt(300.0, 0.0)]);
    assert!(right_angle(&[], None, None, false).is_empty());
    assert_eq!(right_angle(&[pt(1.0, 2.0)], None, None, false), [pt(1.0, 2.0)]);
}

#[test]
fn a_route_has_at_most_two_points_for_each_point_it_goes_through() {
    let points: Vec<Pt> = (0..100).map(|i| pt(f64::from(i) * 3.0, f64::from((i * 7) % 11))).collect();
    let r = right_angle(&points, None, None, false);
    assert!(r.len() <= 2 * points.len());
    assert!(r.windows(2).all(|w| (w[0].x - w[1].x).abs() < SAME || (w[0].y - w[1].y).abs() < SAME), "every leg is level or upright");
}

#[test]
fn the_kinds_of_route_by_edge_style_curved_and_loop() {
    let kinds = |style: &str, same: bool, way: usize| -> Kind {
        let limits = crate::Limits::default();
        let mut reading = crate::Reading::new(&limits);
        let style = crate::style::StyleCache::new().resolve(Some(style), crate::style::CellKind::Connector, &mut reading).unwrap();
        kind_of(&style, same, way)
    };
    assert_eq!(kinds("", false, 0), Kind::Straight);
    assert_eq!(kinds("edgeStyle=orthogonalEdgeStyle;", false, 0), Kind::RightAngle);
    assert_eq!(kinds("edgeStyle=somethingElse;", false, 0), Kind::Straight);
    assert_eq!(kinds("curved=1;", false, 0), Kind::Curved { right_angle: false });
    assert_eq!(kinds("curved=1;edgeStyle=elbowEdgeStyle;", false, 0), Kind::Curved { right_angle: true });
    assert_eq!(kinds("edgeStyle=loopEdgeStyle;", false, 3), Kind::Loop);
    assert_eq!(kinds("", true, 0), Kind::Loop);
    assert_eq!(kinds("", true, 1), Kind::Straight, "a person's own route round the shape is kept");
    assert!(is_routed_by_engine(Kind::RightAngle, 0) && !is_routed_by_engine(Kind::RightAngle, 1) && !is_routed_by_engine(Kind::Straight, 0));
}

#[test]
fn a_loop_goes_out_by_twenty_px_along_and_back() {
    assert_eq!(loop_route(pt(300.0, 10.0), pt(300.0, 40.0)), [pt(300.0, 10.0), pt(320.0, 10.0), pt(320.0, 40.0), pt(300.0, 40.0)]);
}

#[test]
fn a_curved_route_takes_the_control_points_and_knots_of_its_legs() {
    assert_eq!(control_points(&[(1.0, 1.0), (4.0, 1.0)]), [(1.0, 1.0), (1.75, 1.0), (3.25, 1.0), (4.0, 1.0)]);
    let control = control_points(&[(1.0, 1.0), (3.0, 1.0), (3.0, 4.0)]);
    assert_eq!(control, [(1.0, 1.0), (1.5, 1.0), (3.0, 1.0), (3.0, 3.25), (3.0, 4.0)]);
    let near = |a: f64, b: f64| (a - b).abs() < 5.0e-5;
    let k = knots(&control);
    assert_eq!(k.len(), 6);
    assert!(near(k[4], 1.0035) && near(k[5], 2.1215), "{k:?}");
    let long = control_points(&[(0.0, 0.0), (1.0, 0.0), (1.0, 6.0), (2.0, 6.0)]);
    assert_eq!(long.len(), 5, "{long:?}");
    assert_eq!(long[2], (1.0, 3.0));
    let messy = [(0.0, 0.0), (0.0, 0.0), (1.0, 0.0), (3.0, 0.0), (3.0, 4.0)];
    assert_eq!(control_points(&messy), control_points(&[(0.0, 0.0), (3.0, 0.0), (3.0, 4.0)]));
    assert_eq!(control_points(&[(1.0, 1.0), (1.0, 1.0)]), [(1.0, 1.0), (1.0, 1.0)]);
    assert_eq!(control_points(&[]), []);
}
