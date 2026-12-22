use super::*;

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y)
}

#[test]
fn a_path_is_one_run_for_each_move_and_a_close_adds_the_way_back() {
    let mut path = BezPath::new();
    path.move_to((0.0, 0.0));
    path.line_to((1.0, 0.0));
    path.line_to((1.0, 1.0));
    path.close_path();
    path.move_to((5.0, 5.0));
    path.line_to((6.0, 5.0));
    let runs = runs_of(&path);
    assert_eq!(runs.len(), 2);
    assert_eq!(runs[0].segs, [Seg::Line(p(1.0, 0.0)), Seg::Line(p(1.0, 1.0)), Seg::Line(p(0.0, 0.0))], "the closing segment is added");
    assert!(runs[0].closed() && !runs[1].closed());
}

#[test]
fn a_run_that_ends_where_it_started_needs_no_closing_segment() {
    let mut path = BezPath::new();
    path.move_to((0.0, 0.0));
    path.line_to((1.0, 0.0));
    path.line_to((0.0, 0.000_005));
    path.close_path();
    let runs = runs_of(&path);
    assert_eq!(runs[0].segs.len(), 2, "5E-6 from the start is the start");
    assert!(runs[0].closed());
}

#[test]
fn a_point_and_a_move_alone_draw_nothing_and_are_left_out() {
    let mut path = BezPath::new();
    path.move_to((0.0, 0.0));
    path.move_to((3.0, 3.0));
    path.line_to((3.0, 3.000_001));
    path.move_to((7.0, 7.0));
    path.line_to((8.0, 7.0));
    let runs = runs_of(&path);
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].start, p(7.0, 7.0));
    // A line there and back is not a point.
    let mut there_and_back = BezPath::new();
    there_and_back.move_to((0.0, 0.0));
    there_and_back.line_to((2.0, 0.0));
    there_and_back.line_to((0.0, 0.0));
    assert_eq!(runs_of(&there_and_back).len(), 1);
}

#[test]
fn a_quadratic_is_raised_to_the_cubic_with_the_same_curve() {
    let mut path = BezPath::new();
    path.move_to((0.0, 0.0));
    path.quad_to((1.0, 2.0), (2.0, 0.0));
    let runs = runs_of(&path);
    let Seg::Cubic(a, b, to) = runs[0].segs[0] else { panic!("a cubic") };
    assert_eq!(to, p(2.0, 0.0));
    let cubic = kurbo::CubicBez::new(p(0.0, 0.0), a, b, to);
    let quad = kurbo::QuadBez::new(p(0.0, 0.0), p(1.0, 2.0), p(2.0, 0.0));
    for k in 0..=10 {
        let t = f64::from(k) / 10.0;
        assert!(kurbo::ParamCurve::eval(&cubic, t).distance(kurbo::ParamCurve::eval(&quad, t)) < 1e-12);
    }
}

#[test]
fn a_run_reversed_twice_is_the_run_and_each_cubic_turns_its_controls_about() {
    let run =
        Run { start: p(0.0, 0.0), segs: vec![Seg::Line(p(1.0, 0.0)), Seg::Cubic(p(2.0, 1.0), p(3.0, 1.0), p(4.0, 0.0)), Seg::Line(p(4.0, 5.0))] };
    let back = run.reversed();
    assert_eq!(back.start, p(4.0, 5.0));
    assert_eq!(back.segs, [Seg::Line(p(4.0, 0.0)), Seg::Cubic(p(3.0, 1.0), p(2.0, 1.0), p(1.0, 0.0)), Seg::Line(p(0.0, 0.0))]);
    assert_eq!(back.reversed(), run);
}

#[test]
fn a_cubic_that_loops_to_its_own_start_has_extent_through_its_controls() {
    let loop_of_one = Run { start: p(0.0, 0.0), segs: vec![Seg::Cubic(p(2.0, 2.0), p(-2.0, 2.0), p(0.0, 0.0))] };
    assert!(loop_of_one.has_extent() && loop_of_one.closed());
    let nothing = Run { start: p(0.0, 0.0), segs: vec![Seg::Line(p(0.0, 0.0))] };
    assert!(!nothing.has_extent());
}
