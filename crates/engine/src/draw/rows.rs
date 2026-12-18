//! The rows of a connector's route: a path of segments, in the connector's own frame, as `Geometry` rows.
//!
//! Every route DiaCraft writes goes through [`rows`]: the plain polyline (`MoveTo`, then `LineTo`), the curve of a curved connector (`MoveTo`, then one
//! `NURBSTo`), and the rows of a line jump (`ArcTo`, a `MoveTo` for a gap, `PolylineTo`). The cells are constants, as the files hold them
//! (no formula on `X`, `Y` or `A` of a jump's `ArcTo`, `U` `DL` on `A`; `E` is the
//! constructor with plain numbers, `U` `NURBS`), except the last row's `X` of a route that was edited by hand, which follows `Width` as the last row of
//! a file's fixed route does (`edit_foreign.rs`).

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Row, Value};

use super::route::P;
use crate::stencil::number_text;

pub(super) mod cubic;

/// The unit of the cell `A` of an `ArcTo` jump row in the files (drawing units).
pub(super) const BOW_UNIT: &str = "DL";

/// One segment of a path. The pen starts at the first, a [`Seg::Move`].
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Seg {
    /// `MoveTo`: the pen goes to the point without drawing (the start of a path, and the gap of a jump).
    Move(P),
    /// `LineTo`.
    Line(P),
    /// `ArcTo` to a point; `bow` is `A`, the height of the arc above its chord (half the chord for a semicircle), negative to the left of the way the pen
    /// goes.
    Arc { to: P, bow: f64 },
    /// `PolylineTo`: the points on the way to `to`, which is `X` and `Y`; `via` is the constructor `POLYLINE` in `A`.
    Poly { to: P, via: Vec<P> },
    /// `NURBSTo`: a cubic spline, clamped, from the pen through the control points `via` (the pen is the first control point) to `to`, which is the
    /// last. Needs at least two `via`; its knots are those of ([`cubic::knots`]).
    Spline { to: P, via: Vec<P> },
}

pub(super) fn length(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n))).with_unit("IN")
}

pub(super) fn plain(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n)))
}

pub(super) fn put(row: &mut Row, name: &str, cell: Cell) {
    row.cells.insert(CellName::new(name), cell);
}

/// The `POLYLINE(1, 1, x1, y1, ...)` text: lengths in the shape's own units and not shares of its box.
pub(super) fn polyline_text(via: &[P]) -> String {
    let mut text = String::from("POLYLINE(1,1");
    for p in via {
        text.push(',');
        text.push_str(&number_text(p.0));
        text.push(',');
        text.push_str(&number_text(p.1));
    }
    text.push(')');
    text
}

/// The `NURBS(...)` constructor and the cells `A`, `B`, `C`, `D` of the cubic spline whose control points are `control` (the pen, the middle ones and the end): `A` the second-to-last
/// listed knot, `B` the last weight, `C` the first knot, `D` the first weight.
fn spline_cells(row: &mut Row, control: &[P]) {
    let knots = cubic::knots(control);
    let knot = |place: usize| knots.get(place).copied().unwrap_or(0.0);
    let n = control.len();
    let mut text = format!("NURBS({},3,1,1", number_text(knot(n)));
    for (place, p) in control.iter().enumerate().skip(1).take(n.saturating_sub(2)) {
        text.push_str(&format!(",{},{},{},1", number_text(p.0), number_text(p.1), number_text(knot(place))));
    }
    text.push(')');
    put(row, "A", plain(knot(n.saturating_sub(1))));
    put(row, "B", plain(1.0));
    put(row, "C", plain(knot(0)));
    put(row, "D", plain(1.0));
    put(row, "E", Cell::constant(Value::from_text(&text)).with_unit("NURBS"));
}

/// The rows of a path, numbered from 1. With `follow_width` the last row's `X` is `Width*1`, as the last row of a fixed route in a file is: the end
/// of the route stays on the end of the connector when the connector's ends move and its rows do not.
pub(crate) fn rows(segs: &[Seg], follow_width: bool) -> Vec<Arc<Row>> {
    let last = segs.len().saturating_sub(1);
    // Where the pen stands before each segment: the first control point of a spline.
    let mut pen = (0.0, 0.0);
    segs.iter()
        .enumerate()
        .map(|(i, seg)| {
            let ix = u32::try_from(i + 1).unwrap_or(u32::MAX);
            let (kind, to) = match seg {
                Seg::Move(p) => ("MoveTo", *p),
                Seg::Line(p) => ("LineTo", *p),
                Seg::Arc { to, .. } => ("ArcTo", *to),
                Seg::Poly { to, .. } => ("PolylineTo", *to),
                Seg::Spline { to, .. } => ("NURBSTo", *to),
            };
            let mut row = Row { ix: Some(ix), row_type: Some(Arc::from(kind)), ..Row::default() };
            let x = if follow_width && i == last && i > 0 {
                Cell::with_formula("Width*1", Some(Value::from_text(&number_text(to.0)))).with_unit("IN")
            } else {
                length(to.0)
            };
            put(&mut row, "X", x);
            put(&mut row, "Y", length(to.1));
            match seg {
                Seg::Arc { bow, .. } => put(&mut row, "A", plain(*bow).with_unit(BOW_UNIT)),
                Seg::Poly { via, .. } => put(&mut row, "A", Cell::constant(Value::from_text(&polyline_text(via))).with_unit("POLYLINE")),
                Seg::Spline { via, .. } => {
                    let control: Vec<P> = std::iter::once(pen).chain(via.iter().copied()).chain(std::iter::once(to)).collect();
                    spline_cells(&mut row, &control);
                }
                Seg::Move(_) | Seg::Line(_) => {}
            }
            pen = to;
            Arc::new(row)
        })
        .collect()
}

/// The polyline path through points: a `MoveTo` and a `LineTo` for each of the rest.
pub(crate) fn polyline(points: &[P]) -> Vec<Seg> {
    points.iter().enumerate().map(|(i, p)| if i == 0 { Seg::Move(*p) } else { Seg::Line(*p) }).collect()
}

/// The path of a curved connector along the right-angle `route`: the cubic of ([`cubic::control_points`]).
pub(crate) fn curve(route: &[P]) -> Vec<Seg> {
    curve_through(&cubic::control_points(route))
}

/// The path of the cubic whose control points are `control`: it starts on the first and ends on the last. Two points, as a route of no length has, are one straight line.
pub(crate) fn curve_through(control: &[P]) -> Vec<Seg> {
    match cubic::polygon(control).as_slice() {
        [] => Vec::new(),
        [only] => vec![Seg::Move(*only)],
        [first, last] => vec![Seg::Move(*first), Seg::Line(*last)],
        [first, via @ .., last] => vec![Seg::Move(*first), Seg::Spline { to: *last, via: via.to_vec() }],
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use diacraft_geom::kurbo::Point;
    use diacraft_geom::{Nurbs, NurbsCurve};

    use super::*;

    fn text_of(row: &Row, name: &str) -> String {
        row.cells.iter().find(|(n, _)| n.as_str() == name).and_then(|(_, c)| c.value.as_ref()).map(|v| v.text().to_owned()).unwrap_or_default()
    }

    #[test]
    fn a_polyline_is_a_move_and_lines_numbered_from_1() {
        let rows = rows(&polyline(&[(0.0, 0.0), (2.0, 0.0), (2.0, 1.0)]), false);
        let kinds: Vec<_> = rows.iter().map(|r| (r.ix, r.row_type.as_deref().unwrap().to_owned())).collect();
        assert_eq!(kinds, [(Some(1), "MoveTo".to_owned()), (Some(2), "LineTo".to_owned()), (Some(3), "LineTo".to_owned())]);
        assert_eq!(text_of(&rows[2], "X"), "2");
        assert_eq!(text_of(&rows[2], "Y"), "1");
        assert!(rows.iter().all(|r| r.cells.values().all(|c| c.formula.text().is_none())), "constants, as the files hold them");
    }

    #[test]
    fn the_last_x_of_a_route_that_follows_the_width_is_the_width() {
        let rows = rows(&polyline(&[(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (4.0, 1.0)]), true);
        let x = |r: &Row| r.cells.iter().find(|(n, _)| n.as_str() == "X").map(|(_, c)| c.formula.text().map(str::to_owned)).unwrap();
        assert_eq!(x(&rows[3]), Some("Width*1".to_owned()));
        assert!(rows[..3].iter().all(|r| x(r).is_none()));
        // A lone move has no last row to follow with.
        assert!(super::rows(&[Seg::Move((0.0, 0.0))], true)[0].cells.values().all(|c| c.formula.text().is_none()));
    }

    #[test]
    fn a_jump_arc_has_plain_numbers_and_the_unit_dl_on_its_bow() {
        let rows = rows(&[Seg::Move((0.0, 0.0)), Seg::Line((2.47, 0.0)), Seg::Arc { to: (2.53, 0.0), bow: -0.03 }, Seg::Line((4.0, 0.0))], false);
        let arc = &rows[2];
        assert_eq!(arc.row_type.as_deref(), Some("ArcTo"));
        assert_eq!((text_of(arc, "X"), text_of(arc, "Y"), text_of(arc, "A")), ("2.53".to_owned(), "0".to_owned(), "-0.03".to_owned()));
        let a = arc.cells.iter().find(|(n, _)| n.as_str() == "A").map(|(_, c)| c).unwrap();
        assert_eq!(a.unit.as_deref(), Some("DL"));
        assert!(arc.cells.values().all(|c| c.formula.text().is_none()));
    }

    #[test]
    fn a_polyline_jump_holds_its_control_points_in_a_polyline_constructor_in_inches() {
        let rows = rows(&[Seg::Move((0.0, 0.0)), Seg::Poly { to: (2.53, 0.0), via: vec![(2.5, 0.03)] }], false);
        assert_eq!(text_of(&rows[1], "A"), "POLYLINE(1,1,2.5,0.03)");
        let cell = rows[1].cells.iter().find(|(n, _)| n.as_str() == "A").map(|(_, c)| c).unwrap();
        assert_eq!(cell.unit.as_deref(), Some("POLYLINE"));
        let parsed = diacraft_geom::Polyline::from_text("POLYLINE(1,1,2.5,0.03)").unwrap();
        assert_eq!((parsed.x_is_share, parsed.y_is_share, parsed.points.len()), (false, false, 1));
    }

    /// What a curved connector writes for a right-angle route, read from `Geometry1`'s rows as a file holds them: the control points (the pen, each of the constructor's groups, the end),
    /// the listed knots (`C`, the groups', `A` and the constructor's first argument) and the curve they draw.
    struct Written {
        control: Vec<P>,
        knots: Vec<f64>,
        curve: NurbsCurve,
    }

    fn written(route: &[P]) -> Written {
        let out = rows(&curve(route), false);
        let kinds: Vec<&str> = out.iter().map(|r| r.row_type.as_deref().unwrap()).collect();
        assert_eq!(kinds, ["MoveTo", "NURBSTo"], "{route:?}");
        let number = |i: usize, name: &str| text_of(&out[i], name).parse::<f64>().unwrap();
        let nurbs = Nurbs::from_text(&text_of(&out[1], "E")).unwrap();
        assert_eq!(nurbs.degree, 3.0, "A cubic");
        assert!(!nurbs.x_is_share && !nurbs.y_is_share, "local units, type 1");
        assert_eq!((number(1, "B"), number(1, "C"), number(1, "D")), (1.0, 0.0, 1.0));
        assert!(nurbs.points.iter().all(|p| p.weight == 1.0), "every weight 1");
        let mut control = vec![(number(0, "X"), number(0, "Y"))];
        control.extend(nurbs.points.iter().map(|p| (p.x, p.y)));
        control.push((number(1, "X"), number(1, "Y")));
        let mut knots = vec![number(1, "C")];
        knots.extend(nurbs.points.iter().map(|p| p.knot));
        knots.push(number(1, "A"));
        knots.push(nurbs.last_knot);
        let points = control.iter().map(|&(x, y)| Point::new(x, y)).collect();
        let curve = NurbsCurve::new(nurbs.degree, points, vec![1.0; control.len()], &knots).unwrap();
        Written { control, knots, curve }
    }

    /// Whether two numbers are the same to the fourth decimal.
    fn near4(a: f64, b: f64) -> bool {
        (a - b).abs() < 5.0e-5
    }

    /// The control points and the listed knots of the curve written for `route`.
    fn assert_curve(route: &[P], control: &[P], knots: &[f64]) -> NurbsCurve {
        let w = written(route);
        assert_eq!(w.control.len(), control.len(), "{route:?}: {:?}", w.control);
        assert!(w.control.iter().zip(control).all(|(a, b)| near4(a.0, b.0) && near4(a.1, b.1)), "{route:?}: {:?}", w.control);
        assert_eq!(w.knots.len(), knots.len(), "{route:?}: {:?}", w.knots);
        assert!(w.knots.iter().zip(knots).all(|(a, b)| near4(*a, *b)), "{route:?}: {:?}", w.knots);
        w.curve
    }

    fn assert_through(curve: &NurbsCurve, t: f64, at: P) {
        let p = curve.eval(t);
        assert!(near4(p.x, at.0) && near4(p.y, at.1), "at {t}: {p:?}, expected {at:?}");
    }

    #[test]
    fn route_v25_one_leg_is_a_cubic_with_its_inner_control_points_a_quarter_and_three_quarters_along() {
        assert_curve(&[(1.0, 1.0), (4.0, 1.0)], &[(1.0, 1.0), (1.75, 1.0), (3.25, 1.0), (4.0, 1.0)], &[0.0, 0.0, 0.0, 0.0, 1.0]);
    }

    #[test]
    fn route_v26_one_bend_adds_a_quarter_point_on_each_leg() {
        let curve = assert_curve(
            &[(1.0, 1.0), (3.0, 1.0), (3.0, 4.0)],
            &[(1.0, 1.0), (1.5, 1.0), (3.0, 1.0), (3.0, 3.25), (3.0, 4.0)],
            &[0.0, 0.0, 0.0, 0.0, 1.0035, 2.1215],
        );
        assert_through(&curve, curve.domain().1 / 2.0, (2.6442, 1.5944));
    }

    #[test]
    fn route_v27_a_z_has_a_midpoint_on_a_leg_more_than_five_times_a_neighbour() {
        assert_curve(
            &[(1.0, 1.0), (2.0, 1.0), (2.0, 4.0), (3.0, 4.0)],
            &[(1.0, 1.0), (2.0, 1.0), (2.0, 4.0), (3.0, 4.0)],
            &[0.0, 0.0, 0.0, 0.0, 1.2019],
        );
        let curve = assert_curve(
            &[(1.0, 1.0), (1.25, 1.0), (1.25, 4.0), (3.0, 4.0)],
            &[(1.0, 1.0), (1.25, 1.0), (1.25, 2.5), (1.25, 4.0), (3.0, 4.0)],
            &[0.0, 0.0, 0.0, 0.0, 1.0035, 2.1612],
        );
        assert_through(&curve, curve.domain().1 / 2.0, (1.2505, 2.5533));
    }

    #[test]
    fn route_v28_a_u_takes_its_vertices_and_a_long_middle_leg_its_midpoint() {
        let curve = assert_curve(
            &[(1.0, 4.0), (1.0, 5.0), (3.0, 5.0), (3.0, 4.0)],
            &[(1.0, 4.0), (1.0, 5.0), (3.0, 5.0), (3.0, 4.0)],
            &[0.0, 0.0, 0.0, 0.0, 0.6667],
        );
        assert_through(&curve, curve.domain().1 / 2.0, (2.0, 4.75));
        assert_curve(
            &[(1.0, 4.0), (1.0, 4.25), (4.0, 4.25), (4.0, 4.0)],
            &[(1.0, 4.0), (1.0, 4.25), (2.5, 4.25), (4.0, 4.25), (4.0, 4.0)],
            &[0.0, 0.0, 0.0, 0.0, 1.0035, 2.0069],
        );
    }

    #[test]
    fn route_v29_long_end_legs_take_midpoints() {
        assert_curve(
            &[(1.0, 1.0), (3.0, 1.0), (3.0, 1.25), (5.0, 1.25)],
            &[(1.0, 1.0), (2.0, 1.0), (3.0, 1.0), (3.0, 1.25), (4.0, 1.25), (5.0, 1.25)],
            &[0.0, 0.0, 0.0, 0.0, 0.6719, 1.3437, 2.0156],
        );
    }

    #[test]
    fn route_v30_four_bends_round_a_box_keep_the_curve_out_of_it() {
        let route = [(5.5, 5.125), (5.5, 4.875), (4.75, 4.875), (4.75, 3.625), (5.5, 3.625), (5.5, 3.375)];
        let curve = assert_curve(&route, &route, &[0.0, 0.0, 0.0, 0.0, 0.559, 0.9757, 1.5347]);
        // The box B from (5, 3.875) to (6, 4.625): the curve stays outside it, nearest it 0.079 from its upper left corner.
        let (low, high) = curve.domain();
        let at: Vec<Point> = (0..=20_000).map(|i| curve.eval(low + (high - low) * f64::from(i) / 20_000.0)).collect();
        assert!(!at.iter().any(|p| p.x > 5.0 && p.x < 6.0 && p.y > 3.875 && p.y < 4.625), "the curve goes into B");
        let nearest = at.iter().map(|p| (p.x - 5.0).hypot(p.y - 4.625)).fold(f64::INFINITY, f64::min);
        assert!(near4(nearest, 0.0790), "{nearest}");
    }

    #[test]
    fn the_curve_of_a_route_walked_back_is_the_same_curve() {
        for route in [
            vec![(1.0, 1.0), (4.0, 1.0)],
            vec![(1.0, 1.0), (3.0, 1.0), (3.0, 4.0)],
            vec![(1.0, 1.0), (1.25, 1.0), (1.25, 4.0), (3.0, 4.0)],
            vec![(1.0, 1.0), (3.0, 1.0), (3.0, 1.25), (5.0, 1.25)],
        ] {
            let there = written(&route).curve;
            let back = written(&route.iter().rev().copied().collect::<Vec<_>>()).curve;
            let ((low, high), (low_back, high_back)) = (there.domain(), back.domain());
            assert!((low - low_back).abs() < 1.0e-6 && (high - high_back).abs() < 1.0e-6, "{route:?}");
            for step in 0..=40 {
                let t = low + (high - low) * f64::from(step) / 40.0;
                let (a, b) = (there.eval(t), back.eval(low + high - t));
                assert!((a.x - b.x).abs() < 1.0e-6 && (a.y - b.y).abs() < 1.0e-6, "{route:?} at {t}: {a:?} {b:?}");
            }
        }
    }
}
