use diacraft_geom::kurbo::Vec2;

use super::*;

fn at(x: f64, y: f64) -> Point {
    Point::new(x, y)
}

/// How far `p` is from the path through `points`.
fn away(points: &[[f64; 2]], p: [f64; 2]) -> f64 {
    points
        .windows(2)
        .map(|pair| {
            let (a, b) = (pair[0], pair[1]);
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / (dx * dx + dy * dy).max(1e-300)).clamp(0.0, 1.0);
            (p[0] - a[0] - t * dx).hypot(p[1] - a[1] - t * dy)
        })
        .fold(f64::INFINITY, f64::min)
}

#[test]
fn points_on_one_line_are_flat() {
    assert!(is_flat(&[]) && is_flat(&[[3.0, 4.0]]) && is_flat(&[[3.0, 4.0], [3.0, 4.0]]));
    assert!(is_flat(&[[0.0, 0.0], [10.0, 20.0], [5.0, 10.0], [0.0, 0.0]]), "there and back again");
    assert!(!is_flat(&[[0.0, 0.0], [10.0, 0.0], [10.0, 0.01], [0.0, 0.0]]));
}

#[test]
fn a_closed_run_is_a_figure_that_ends_where_it_begins() {
    let steps = [Step::Move(at(0.0, 0.0)), Step::Line(at(1.0, 0.0)), Step::Line(at(0.0, 1.0)), Step::Close];
    let made = figures(&steps, 96.0);
    assert_eq!(made.len(), 1);
    assert!(made[0].closed);
    let (points, off) = points(&made[0], Affine::scale(96.0), 20_000);
    assert_eq!(points, [[0.0, 0.0], [96.0, 0.0], [0.0, 96.0], [0.0, 0.0]]);
    assert_eq!(off, NEAR);
}

#[test]
fn a_run_goes_on_from_the_end_of_the_one_before() {
    let steps = [
        Step::Move(at(0.0, 0.0)),
        Step::Line(at(1.0, 0.0)),
        Step::Move(at(1.0, 0.0)),
        Step::Line(at(1.0, 1.0)),
        Step::Move(at(1.0, 1.0)),
        Step::Line(at(0.0, 0.0)),
        Step::Move(at(5.0, 5.0)),
        Step::Line(at(6.0, 5.0)),
    ];
    let made = figures(&steps, 96.0);
    assert_eq!(made.iter().map(|figure| figure.closed).collect::<Vec<_>>(), [true, false]);
    assert_eq!(points(&made[0], Affine::IDENTITY, 100).0, [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 0.0]]);
}

#[test]
fn an_arc_stays_within_a_quarter_of_a_pixel() {
    let quarter = Step::Arc { to: at(0.0, 2.0), radii: Vec2::new(2.0, 2.0), rotation: 0.0, sweep: std::f64::consts::FRAC_PI_2 };
    let made = figures(&[Step::Move(at(2.0, 0.0)), quarter], 96.0);
    let (points, _) = points(&made[0], Affine::scale(96.0), 20_000);
    assert!(points.len() > 4, "{}", points.len());
    for n in 0..=100 {
        let angle = std::f64::consts::FRAC_PI_2 * f64::from(n) / 100.0;
        let on_the_arc = [192.0 * angle.cos(), 192.0 * angle.sin()];
        assert!(away(&points, on_the_arc) <= 0.26, "{angle}");
    }
    assert!(points.iter().all(|p| (p[0].hypot(p[1]) - 192.0).abs() < 0.01), "every point is on the arc, on its own side");
}

#[test]
fn a_path_of_too_many_points_is_thinned_by_the_least_distance_that_will_do() {
    // A wave of 4,000 points, three px high.
    let wave: Vec<Step> = (0..4_000)
        .map(|n| at(f64::from(n), 3.0 * (f64::from(n) / 7.0).sin()))
        .enumerate()
        .map(|(n, p)| if n == 0 { Step::Move(p) } else { Step::Line(p) })
        .collect();
    let made = figures(&wave, 1.0);
    let (whole, off) = points(&made[0], Affine::IDENTITY, 20_000);
    assert_eq!((whole.len(), off), (4_000, NEAR));
    let (few, off) = points(&made[0], Affine::IDENTITY, 1_000);
    assert!(few.len() <= 1_000 && few.len() > 500, "{}", few.len());
    assert!(off > NEAR && off < 3.0, "{off}");
    assert_eq!((few.first(), few.last()), (whole.first(), whole.last()));
    for p in &whole {
        assert!(away(&few, *p) <= off, "{p:?} is {} away", away(&few, *p));
    }
}

/// The cuts are worked out before they are made: at a quarter of a pixel the first of these curves would take a million points, and the second more than there is room for.
#[test]
fn a_curve_of_huge_numbers_is_cut_into_few_pieces() {
    for far in [1e12, 1e100, 1e280] {
        let steps = [Step::Move(at(0.0, 0.0)), Step::Cubic(at(0.0, far), at(far, far), at(far, 0.0)), Step::Quad(at(far, far), at(0.0, 0.0))];
        let (made, off) = points(&figures(&steps, 96.0)[0], Affine::scale(96.0), 1_000);
        // What stays of the curves: their ends at least, and a curve's bend where its numbers leave room for one.
        let few = if far < 1e200 { 10 } else { 3 };
        assert!((few..=1_000).contains(&made.len()) && off > NEAR, "{far}: {}", made.len());
        let turn = Step::Arc { to: at(-far, 0.0), radii: Vec2::new(far, far), rotation: 0.0, sweep: std::f64::consts::PI };
        let (made, _) = points(&figures(&[Step::Move(at(far, 0.0)), turn], 96.0)[0], Affine::scale(96.0), 1_000);
        // An arc whose numbers are past use is drawn straight, and never left out.
        let few = if far * far * far * far < f64::MAX { 10 } else { 2 };
        assert!((few..=1_000).contains(&made.len()), "{far}: {}", made.len());
    }
    for past_use in [f64::MAX, f64::INFINITY, f64::NAN] {
        let steps = [Step::Move(at(0.0, 0.0)), Step::Quad(at(past_use, 0.0), at(1.0, 1.0))];
        assert_eq!(points(&figures(&steps, 96.0)[0], Affine::scale(96.0), 1_000), (Vec::new(), f64::INFINITY));
    }
}

#[test]
fn a_path_that_turns_back_keeps_its_far_point() {
    let points: Vec<[f64; 2]> = vec![[0.0, 0.0], [50.0, 0.0], [100.0, 0.0], [50.0, 0.0], [0.0, 0.0], [-50.0, 0.0]];
    let thin = thinned(&points, 1.0);
    assert_eq!(thin, [[0.0, 0.0], [100.0, 0.0], [-50.0, 0.0]]);
    assert_eq!(thinned(&[[1.0, 2.0]], 1.0), [[1.0, 2.0]]);
    assert_eq!(thinned(&[], 1.0), Vec::<[f64; 2]>::new());
}
