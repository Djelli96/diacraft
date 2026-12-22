use super::*;

/// The values of a grid of points, from the smallest number to the largest, with both zeros, a unit of the subnormal numbers, and the numbers a way is halved at.
const GRID: [f64; 17] = [
    0.0,
    -0.0,
    5e-324,
    -5e-324,
    1e-323,
    f64::MIN_POSITIVE,
    -f64::MIN_POSITIVE,
    1.0,
    -1.0,
    1e154,
    -1e154,
    f64::MAX / 4.0,
    f64::MIN / 4.0,
    f64::MAX / 2.0,
    f64::MIN / 2.0,
    f64::MAX,
    f64::MIN,
];

/// The premise of `scaled_to_unit` (it does not test for a way that is 0 or not finite): the way between two distinct finite points is finite and not (0, 0), over every pair of the
/// points whose parts are of `GRID` (289 points, about 83,000 pairs), and a way is scaled to a pair with a larger part of 1 to the largest number, which is finite and keeps its signs.
#[test]
fn the_way_between_two_distinct_points_is_finite_and_not_nothing() {
    let points: Vec<Point> = GRID.iter().flat_map(|&x| GRID.iter().map(move |&y| Point::new(x, y))).collect();
    let mut pairs = 0u32;
    for &a in &points {
        for &b in &points {
            if a == b {
                continue;
            }
            let (dx, dy) = way(a, b);
            assert!(dx.is_finite() && dy.is_finite(), "the way from {a:?} to {b:?} is finite: ({dx:?}, {dy:?})");
            assert!(dx != 0.0 || dy != 0.0, "the way from {a:?} to {b:?} is not nothing");
            let (sx, sy) = scaled_to_unit(dx, dy).unwrap_or((f64::NAN, f64::NAN));
            let larger = sx.abs().max(sy.abs());
            assert!(sx.is_finite() && sy.is_finite() && larger >= 1.0, "the scaled way from {a:?} to {b:?}: ({sx:?}, {sy:?})");
            assert!(sx == 0.0 || sx.is_sign_negative() == dx.is_sign_negative(), "x keeps its sign: {a:?} to {b:?}");
            assert!(sy == 0.0 || sy.is_sign_negative() == dy.is_sign_negative(), "y keeps its sign: {a:?} to {b:?}");
            pairs += 1;
        }
    }
    assert!(pairs > 80_000, "the pairs were walked: {pairs}");
}

/// The nearest point of the window the plain way, by clamping: the distance from a point is the larger of its two distances to the clamped point.
fn plain_apart(p: Point, w: Rect) -> f64 {
    (p.x - p.x.clamp(w.x0, w.x1)).abs().max((p.y - p.y.clamp(w.y0, w.y1)).abs())
}

/// Which point the line is worked from is the nearer one, the first if they are as near. Over pairs of the points of a grid in each of several windows (29 by 29 points, in quarters
/// of the window's size, from three sizes before the window to three after it on both axes), so that every side, corner, edge, inside, tie and unequal depth inside is paired with
/// every other kind, the answer is the nearer by the larger axis, worked the plain way by clamping.
#[test]
fn the_line_is_worked_from_the_point_nearer_the_window_and_the_first_when_they_are_as_near() {
    let windows = [
        Rect::new(100.0, 200.0, 110.0, 210.0),
        Rect::new(1.0, 1.0, 3.0, 3.0),
        Rect::new(-3.0, -3.0, -1.0, -1.0),
        Rect::new(0.0, 0.0, 4.0, 2.0),
        Rect::new(-2.0, 5.0, -1.0, 9.0),
        Rect::new(0.25, 0.5, 0.5, 0.75),
    ];
    let mut checked = 0u32;
    for w in windows {
        let (step_x, step_y) = ((w.x1 - w.x0) / 2.0, (w.y1 - w.y0) / 2.0);
        let grid: Vec<Point> = (-12..=16)
            .flat_map(|i| (-12..=16).map(move |j| (i, j)))
            .map(|(i, j)| Point::new(w.x0 + f64::from(i) * step_x * 0.5, w.y0 + f64::from(j) * step_y * 0.5))
            .collect();
        for (n, &a) in grid.iter().enumerate() {
            // Every point against every third of the others, from a start that moves with it (the grid has 841 points).
            for &b in grid.iter().skip(n % 3).step_by(3) {
                let want = if plain_apart(b, w) < plain_apart(a, w) { b } else { a };
                assert_eq!(nearer(a, b, w), want, "window {w:?}, from {a:?} and {b:?}");
                checked += 1;
            }
        }
        // The cases that name each of the four sides: a point just outside it, and a far one outside the opposite side, in either order.
        let middle = Point::new((w.x0 + w.x1) / 2.0, (w.y0 + w.y1) / 2.0);
        let (reach_x, reach_y) = (w.x1 - w.x0, w.y1 - w.y0);
        let sides = [
            (Point::new(w.x0 - 0.1 * reach_x, middle.y), Point::new(w.x1 + 0.5 * reach_x, middle.y)),
            (Point::new(w.x1 + 0.1 * reach_x, middle.y), Point::new(w.x0 - 0.5 * reach_x, middle.y)),
            (Point::new(middle.x, w.y0 - 0.1 * reach_y), Point::new(middle.x, w.y1 + 0.5 * reach_y)),
            (Point::new(middle.x, w.y1 + 0.1 * reach_y), Point::new(middle.x, w.y0 - 0.5 * reach_y)),
        ];
        for (near, far) in sides {
            assert_eq!(nearer(near, far, w), near, "window {w:?}: {near:?} is nearer than {far:?}");
            assert_eq!(nearer(far, near, w), near, "window {w:?}: {near:?} is nearer than {far:?}, given second");
        }
    }
    assert!(checked > 100_000, "the grid was walked: {checked} pairs");
    // As near, tie after tie: the first. Two points of the window (one deeper in), and two the same distance out on different sides.
    let w = Rect::new(0.0, 0.0, 4.0, 4.0);
    assert_eq!(nearer(Point::new(2.0, 2.0), Point::new(0.0, 0.0), w), Point::new(2.0, 2.0));
    assert_eq!(nearer(Point::new(0.0, 0.0), Point::new(2.0, 2.0), w), Point::new(0.0, 0.0));
    assert_eq!(nearer(Point::new(-1.0, 2.0), Point::new(2.0, 5.0), w), Point::new(-1.0, 2.0));
    assert_eq!(nearer(Point::new(2.0, 5.0), Point::new(-1.0, 2.0), w), Point::new(2.0, 5.0));
    // One a subnormal number outside the window and the other in it: the one in it, though the difference is lost in a scale of a quarter.
    let outside = Point::new(5e-324, 0.0);
    let in_it = Point::new(-1.0, 3.0);
    let window = Rect::new(-28.9, -1e308, 0.0, 1e299);
    assert_eq!(nearer(outside, in_it, window), in_it);
    assert_eq!(nearer(in_it, outside, window), in_it);
}
