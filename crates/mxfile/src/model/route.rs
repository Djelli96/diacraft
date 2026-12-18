//! The route of a connector (S-R28): draw.io stores a connector's waypoints and not the route its `edgeStyle` computes
//! from them, and its routers are not documented, so the route here is **approximate** and honours every waypoint exactly.
//!
//! * **No `edgeStyle`** (or `none`, or a name that no style has): straight segments through the waypoints in order.
//! * **A right-angle style** (`orthogonalEdgeStyle`, `segmentEdgeStyle`, `elbowEdgeStyle`, `entityRelationEdgeStyle`, `isometricEdgeStyle`, `sideToSideEdgeStyle`, `topToBottomEdgeStyle`):
//!   the points joined two by two by a level leg and an upright one (no bend where two points are on one line), the waypoints kept as points of the route. **Which leg comes first**
//!   in a pair: a pair that begins at a source fixed on a left or right side begins level, on a top or bottom side upright (the way out of the shape); a pair that ends at a target fixed on a
//!   top or bottom side ends upright, on a left or right side level (the way in); any other pair begins with the turn after the leg before it (level after an upright leg, upright after a level
//!   one: "horizontal first when the preceding segment was vertical"); and the first pair of a connector with nothing fixed is level, or upright with `elbow=vertical`. With no waypoint the
//!   same rules make the provisional route that the engine replaces by its own (design §5.3).
//! * **`curved=1`**: the cubic: the route's vertices with a quarter point on each leg of a route of one or two legs and the midpoint of each long leg of a route
//!   of more, as a `MoveTo` and one `NURBSTo` of degree 3.
//! * **`loopEdgeStyle`, and a connector whose two ends are one shape**: out of the shape's right side by 20 px, along it and back in, three legs.

use super::kit::{Forms, length, plain, row, value};
use crate::error::DrawioError;
use crate::geom::Pt;
use crate::style::{Key, Style};

/// A leg's direction on the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Axis {
    /// Level: along x.
    Level,
    /// Upright: along y.
    Upright,
}

impl Axis {
    fn other(self) -> Axis {
        match self {
            Axis::Level => Axis::Upright,
            Axis::Upright => Axis::Level,
        }
    }
}

/// What kind of route a connector's style asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    /// Straight segments through the waypoints.
    Straight,
    /// Level and upright legs.
    RightAngle,
    /// A cubic spline over the control points gives the straight route or the right-angle one.
    Curved { right_angle: bool },
    /// A loop out of the shape's right side.
    Loop,
}

/// The `edgeStyle` names that route with right angles (S-R28).
fn is_right_angle(name: &str) -> bool {
    matches!(
        name,
        "orthogonalEdgeStyle"
            | "segmentEdgeStyle"
            | "elbowEdgeStyle"
            | "entityRelationEdgeStyle"
            | "isometricEdgeStyle"
            | "sideToSideEdgeStyle"
            | "topToBottomEdgeStyle"
    )
}

/// The kind of route of a connector of `style`: a loop for `loopEdgeStyle`, and for a connector whose ends are one shape (`same_shape`) that has no waypoint (a person's own route round
/// it is kept); else by `edgeStyle` and `curved`.
pub(super) fn kind_of(style: &Style, same_shape: bool, waypoints: usize) -> Kind {
    let name = style.text(Key::EdgeStyle);
    if name == Some("loopEdgeStyle") || (same_shape && waypoints == 0) {
        return Kind::Loop;
    }
    let right_angle = name.is_some_and(is_right_angle);
    match (style.flag(Key::Curved), right_angle) {
        (true, ra) => Kind::Curved { right_angle: ra },
        (false, true) => Kind::RightAngle,
        (false, false) => Kind::Straight,
    }
}

/// Whether the engine routes the connector at import (design §5.3): a right-angle route, or a curve over one, with no waypoint.
pub(super) fn is_routed_by_engine(kind: Kind, waypoints: usize) -> bool {
    waypoints == 0 && matches!(kind, Kind::RightAngle | Kind::Curved { right_angle: true })
}

/// Two numbers are one when they are this near, in px.
const SAME: f64 = 1.0e-6;

/// The axis a pair that bends begins along: the way out of a fixed source when it is the first pair, else the way into a fixed target (the last leg is along `arrive`, so the first is
/// the other) when it is the last, else the turn after the leg before it, else level (or upright with `elbow=vertical`).
fn lead_of(first: bool, last: bool, depart: Option<Axis>, arrive: Option<Axis>, before: Option<Axis>, upright_first: bool) -> Axis {
    let by_rule = if first && depart.is_some() {
        depart
    } else if last && arrive.is_some() {
        arrive.map(Axis::other)
    } else {
        before.map(Axis::other)
    };
    by_rule.unwrap_or(if upright_first { Axis::Upright } else { Axis::Level })
}

/// The route through `points` (the begin, the waypoints and the end) by right angles: see the module's rules. `depart` is the axis the first leg must start along when the source is
/// fixed on a side, `arrive` the axis the last leg must end along when the target is, and `upright_first` is `elbow=vertical`.
pub(super) fn right_angle(points: &[Pt], depart: Option<Axis>, arrive: Option<Axis>, upright_first: bool) -> Vec<Pt> {
    let mut out = Vec::with_capacity(points.len().saturating_mul(2));
    let Some(first) = points.first() else { return out };
    out.push(*first);
    let pairs = points.len().saturating_sub(1);
    let mut before: Option<Axis> = None;
    for i in 0..pairs {
        let (Some(a), Some(b)) = (points.get(i), points.get(i + 1)) else { break };
        let level = (a.y - b.y).abs() < SAME;
        let upright = (a.x - b.x).abs() < SAME;
        match (level, upright) {
            (true, true) => {}
            (true, false) => before = Some(Axis::Level),
            (false, true) => before = Some(Axis::Upright),
            (false, false) => {
                let lead = lead_of(i == 0, i + 1 == pairs, depart, arrive, before, upright_first);
                out.push(match lead {
                    Axis::Level => Pt { x: b.x, y: a.y },
                    Axis::Upright => Pt { x: a.x, y: b.y },
                });
                before = Some(lead.other());
            }
        }
        out.push(*b);
    }
    out
}

/// How far a loop reaches out of the shape's side, in px.
pub(super) const LOOP_OUT: f64 = 20.0;

/// The loop from `begin` to `end`: out to the right of both by [`LOOP_OUT`] px, along, and back.
pub(super) fn loop_route(begin: Pt, end: Pt) -> Vec<Pt> {
    let x = begin.x.max(end.x) + LOOP_OUT;
    vec![begin, Pt { x, y: begin.y }, Pt { x, y: end.y }, end]
}

/// A point in the connector's own frame, in inches.
type Local = (f64, f64);

/// Lengths that differ by less than this are the same in the connector's frame: the rounding of a route carried into it and of cells rounded to nine places.
const FRAME_SAME: f64 = 1.0e-6;

/// A leg of a route of three legs or more takes its midpoint when it is more than this many times as long as the shorter of the legs beside it.
const LONG_LEG: f64 = 5.0;

fn distance(a: Local, b: Local) -> f64 {
    (b.0 - a.0).hypot(b.1 - a.1)
}

/// The point `share` of the way from `a` to `b`.
fn between(a: Local, b: Local, share: f64) -> Local {
    (a.0 + (b.0 - a.0) * share, a.1 + (b.1 - a.1) * share)
}

/// The control points of the cubic a curved connector draws along `route`. A route of no length is its two ends.
fn control_points(route: &[Local]) -> Vec<Local> {
    let vertices = vertices(route);
    match *vertices.as_slice() {
        [a, b] => vec![a, between(a, b, 0.25), between(a, b, 0.75), b],
        [a, corner, b] => vec![a, between(a, corner, 0.25), corner, between(corner, b, 0.75), b],
        _ if vertices.len() >= 4 => with_midpoints(&vertices),
        _ => route.first().into_iter().chain(route.get(1..).and_then(<[Local]>::last)).copied().collect(),
    }
}

/// The begin, every corner and the end of the route `vertices`, with the midpoint of each long leg.
fn with_midpoints(vertices: &[Local]) -> Vec<Local> {
    let lengths: Vec<f64> = vertices.windows(2).map(|leg| leg.first().zip(leg.last()).map_or(0.0, |(a, b)| distance(*a, *b))).collect();
    let mut out: Vec<Local> = vertices.first().copied().into_iter().collect();
    for (at, (leg, &length)) in vertices.windows(2).zip(&lengths).enumerate() {
        let &[a, b] = leg else { continue };
        let before = at.checked_sub(1).and_then(|i| lengths.get(i));
        let shortest = before.into_iter().chain(lengths.get(at + 1)).copied().fold(f64::INFINITY, f64::min);
        if length - LONG_LEG * shortest > FRAME_SAME {
            out.push(between(a, b, 0.5));
        }
        out.push(b);
    }
    out
}

/// `points` without the repeats and the points that lie between their neighbours (item 9), to the tolerance of cells rounded to nine places.
fn vertices(points: &[Local]) -> Vec<Local> {
    let mut out: Vec<Local> = Vec::with_capacity(points.len());
    for &p in points {
        if out.last().is_some_and(|&last| distance(last, p) < FRAME_SAME) {
            continue;
        }
        while let [.., a, b] = out[..] {
            if on_leg(a, p, b) {
                out.pop();
            } else {
                break;
            }
        }
        out.push(p);
    }
    out
}

/// Whether `p` lies on the leg from `a` to `b`.
fn on_leg(a: Local, b: Local, p: Local) -> bool {
    let length = distance(a, b);
    if length < FRAME_SAME {
        return distance(a, p) < FRAME_SAME;
    }
    let (ux, uy) = ((b.0 - a.0) / length, (b.1 - a.1) / length);
    let (x, y) = (p.0 - a.0, p.1 - a.1);
    let along = x * ux + y * uy;
    (x * uy - y * ux).abs() < FRAME_SAME && along > -FRAME_SAME && along < length + FRAME_SAME
}

/// The listed knots of the clamped cubic on `control`: four 0s, then one for each control point past the fourth, each the one before plus a third of the distance between two
/// control points three places apart. The last is then implied three more times.
fn knots(control: &[Local]) -> Vec<f64> {
    let mut out = vec![0.0; 4];
    let mut last = 0.0;
    for four in control.windows(4) {
        if let &[a, _, _, b] = four {
            last += distance(a, b) / 3.0;
            out.push(last);
        }
    }
    out
}

/// A route of points in the connector's own frame (inches), as the rows of its `Geometry` section, numbered from 1. `Straight` and `RightAngle` routes are a `MoveTo` and a `LineTo` for
/// each point after the first; a curve is the cubic, a `MoveTo` and one `NURBSTo` of degree 3; a route that gives fewer than three control points is a line either way.
/// `follow_width` makes the last row's `X` the formula `Width*1`, as a route set by hand has it, so that its end stays on the connector's end when the ends move.
pub(super) fn rows(
    forms: &mut Forms<'_>,
    local: &[Local],
    curved: bool,
    follow_width: bool,
) -> Result<Vec<std::sync::Arc<diacraft_doc::Row>>, DrawioError> {
    if curved {
        let control = control_points(local);
        return if control.len() >= 3 { spline_rows(forms, &control, follow_width) } else { line_rows(forms, &control, follow_width) };
    }
    line_rows(forms, local, follow_width)
}

/// The rows of a straight route, numbered from 1: a `MoveTo` and a `LineTo` for each point after the first.
fn line_rows(forms: &mut Forms<'_>, points: &[Local], follow_width: bool) -> Result<Vec<std::sync::Arc<diacraft_doc::Row>>, DrawioError> {
    let mut out = Vec::with_capacity(points.len());
    let last = points.len().saturating_sub(1);
    for (i, p) in points.iter().enumerate() {
        let ix = u32::try_from(i + 1).unwrap_or(u32::MAX);
        let x = if follow_width && i == last && i > 0 { forms.length("Width*1", p.0)? } else { length(p.0) };
        out.push(row(ix, Some(if i == 0 { "MoveTo" } else { "LineTo" }), vec![("X", x), ("Y", length(p.1))]));
    }
    Ok(out)
}

/// The rows of a cubic spline along `control`, numbered from 1: a `MoveTo` to the first control point and one `NURBSTo` of degree 3 to the last, with the control points between
/// in its constructor.
fn spline_rows(forms: &mut Forms<'_>, control: &[Local], follow_width: bool) -> Result<Vec<std::sync::Arc<diacraft_doc::Row>>, DrawioError> {
    let mut out = Vec::with_capacity(2);
    let (Some(first), Some(to)) = (control.first(), control.last()) else { return Ok(out) };
    out.push(row(1, Some("MoveTo"), vec![("X", length(first.0)), ("Y", length(first.1))]));
    let knots = knots(control);
    let knot = |place: usize| knots.get(place).copied().unwrap_or(0.0);
    let n = control.len();
    let mut text = format!("NURBS({},3,1,1", value(knot(n)).text());
    for (place, p) in control.iter().enumerate().skip(1).take(n.saturating_sub(2)) {
        text.push_str(&format!(",{},{},{},1", value(p.0).text(), value(p.1).text(), value(knot(place)).text()));
    }
    text.push(')');
    let e = diacraft_doc::Cell::constant(diacraft_doc::Value::from_text(&text)).with_unit("NURBS");
    let x = if follow_width { forms.length("Width*1", to.0)? } else { length(to.0) };
    out.push(row(
        2,
        Some("NURBSTo"),
        vec![
            ("X", x),
            ("Y", length(to.1)),
            ("A", plain(knot(n.saturating_sub(1)))),
            ("B", plain(1.0)),
            ("C", plain(knot(0))),
            ("D", plain(1.0)),
            ("E", e),
        ],
    ));
    Ok(out)
}

#[cfg(test)]
mod tests {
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
}
