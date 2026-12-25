//! The curves of an outline: an ellipse, walked for every reading, and the curves of a tile's rows, followed as the page draws them.

use std::cell::Cell;

use diacraft_engine::doc::{EffectiveRow, SectionKey, SheetRef};
use diacraft_engine::draw::worked::Worked;
use diacraft_geom::{Bound, DrawStep, GeomRow, build_row_draws};
use kurbo::{CubicBez, ParamCurve, Point, QuadBez, Size};

use super::{ELLIPSE_SEGMENTS, MAX_ROWS};
use crate::edit::geom::P;

/// The most points that the curves of one scene add to its outlines: twice what a tile draws.
const MOST_POINTS: usize = 40_000;
/// The most multiplications the splines of one scene may spend (one evaluation of a degree 3 curve costs about 32).
const MOST_WORK: u64 = 20_000_000;
/// The most bytes of `NURBS` constructors (`E`) one scene reads.
const MOST_TEXT: usize = 4 * 1024 * 1024;

/// How far a straight piece may stand from its curve, as a share of the longer side of the shape, or of the curve where it reaches farther: a tenth of a pixel in a tile of 200.
const SAG: f64 = 5.0e-4;
/// The most straight pieces that one segment of a curve is cut into.
const MOST_PIECES: u32 = 64;

/// What the readings of one scene may still follow of the curves of its rows: the points they add, the work of their splines and the text of their constructors. **Only a tile follows them**
/// (`Scene::build_all`, `Scene::begin_all`): the pointer takes such a curve as a straight piece to where it ends.
pub(super) struct Curves {
    points: Cell<usize>,
    work: Cell<u64>,
    text: Cell<usize>,
}

impl Curves {
    /// The room of a scene; none where it is not read for a `tile`.
    pub(super) fn of(tile: bool) -> Self {
        Curves { points: Cell::new(if tile { MOST_POINTS } else { 0 }), work: Cell::new(MOST_WORK), text: Cell::new(MOST_TEXT) }
    }

    /// Adds to the path under way (`path`, and in `held` how many of its points are past what its rows count for) the curve that the first of `rows` draws from the path's end, as the page draws
    /// it. → How many of the rows after it are the same curve's: the knots of a spline. `None` for a row that is left to the caller: one that draws no curve, an arc of an ellipse that lies along
    /// the shape's axes (which every reading walks), a spline that the page breaks or cannot draw, and a curve past the room.
    pub(super) fn follow(
        &self,
        worked: &Worked<'_>,
        (sheet, key): (&SheetRef, &SectionKey),
        rows: &[EffectiveRow<'_>],
        (path, held): (&mut Vec<P>, &mut usize),
        size: (f64, f64),
    ) -> Option<usize> {
        let room = self.points.get();
        let (row, after) = rows.split_first().filter(|_| room > 0)?;
        let knots = match row.row_type.as_deref()? {
            "SplineStart" => after.iter().take(MAX_ROWS).take_while(|row| row.row_type.as_deref() == Some("SplineKnot")).count(),
            "ArcTo" | "EllipticalArcTo" | "RelEllipticalArcTo" | "RelCubBezTo" | "RelQuadBezTo" | "NURBSTo" => 0,
            _ => return None,
        };
        let pen = path.last().map(|pen| Point::new(pen.0, pen.1))?;
        self.text.set(self.text.get().checked_sub(constructor_bytes(row))?);
        let (curve, left_out) = worked.geom_rows(sheet, key, rows.get(..=knots)?);
        let along_the_axes = matches!(curve.first(), Some(GeomRow::EllipticalArcTo { angle, .. }) if angle.abs() < 1.0e-9);
        if left_out > 0 || along_the_axes {
            return None;
        }
        let steps = self.drawn(pen, curve, size)?;
        let points = walked(pen, &steps, size.0.abs().max(size.1.abs()), room)?;
        self.points.set(room.saturating_sub(points.len()));
        *held = held.saturating_add(points.len());
        path.extend(points);
        Some(knots)
    }

    /// The steps that `curve`, the rows of one curve, makes from `pen`, by the page's own rules. `None` for one past the room, which leaves no work for another spline: what it spent is not told.
    fn drawn(&self, pen: Point, curve: Vec<GeomRow>, (width, height): (f64, f64)) -> Option<Vec<DrawStep>> {
        let rows: Vec<GeomRow> = std::iter::once(GeomRow::MoveTo { x: pen.x, y: pen.y }).chain(curve).collect();
        let bound = Bound { curve_work: self.work.get(), path_elements: self.points.get() };
        let drawn = build_row_draws(&rows, Size::new(width, height), bound);
        self.work.set(drawn.as_ref().map_or(0, |drawn| self.work.get().saturating_sub(drawn.curve_work)));
        drawn.ok()?.rows.into_iter().nth(1).map(|curve| curve.steps)
    }
}

/// An ellipse as a closed path: its centre, a point on its right and a point on its top, taken as axis-aligned. **The first point is repeated at the end**, as the corners of a polygon
/// are (a tile draws a path that comes back to where it began as an outline, and one that does not as a line with a gap in it).
pub(super) fn ellipse(x: f64, y: f64, a: f64, d: f64) -> Vec<P> {
    let (rx, ry) = ((a - x).abs(), (d - y).abs());
    let mut points: Vec<P> = (0..ELLIPSE_SEGMENTS)
        .map(|i| {
            let angle = std::f64::consts::TAU * i as f64 / ELLIPSE_SEGMENTS as f64;
            (x + rx * angle.cos(), y + ry * angle.sin())
        })
        .collect();
    if let Some(first) = points.first().copied() {
        points.push(first);
    }
    points
}

/// The bytes of the `NURBS` constructor that `row` holds as saved, which is read whole: 0 for a row with none.
fn constructor_bytes(row: &EffectiveRow<'_>) -> usize {
    let found = row.cells.iter().find(|(name, _)| name.as_str() == "E").and_then(|(_, found)| found.value.cell);
    found.and_then(|cell| cell.value.as_ref()).map_or(0, |value| value.text().len())
}

/// The points after `pen` of the curve that `steps` draw from it, on a shape whose longer side is `side`: every straight piece is within [`SAG`] of the curve. `None` for a curve with a gap, for
/// one of more than `room` points, and for one of numbers so great that a point of it is none (a path with such a point is not drawn at all).
fn walked(pen: Point, steps: &[DrawStep], side: f64, room: usize) -> Option<Vec<P>> {
    let far = steps.iter().map(|step| match *step {
        DrawStep::Jump(to) | DrawStep::Line(to) | DrawStep::Quad(_, to) | DrawStep::Cubic(_, _, to) => (to - pen).hypot(),
    });
    let sag = SAG * far.fold(side, f64::max);
    let (mut points, mut from) = (Vec::new(), pen);
    for step in steps {
        let (curve, to) = match *step {
            DrawStep::Jump(_) => return None,
            DrawStep::Line(to) => (None, to),
            DrawStep::Quad(via, to) => (Some(QuadBez::new(from, via, to).raise()), to),
            DrawStep::Cubic(first, second, to) => (Some(CubicBez::new(from, first, second, to)), to),
        };
        if let Some(curve) = curve {
            let pieces = pieces_of(&curve, sag);
            points.extend((1..pieces).map(|at| curve.eval(f64::from(at) / f64::from(pieces))).map(|p| (p.x, p.y)));
        }
        points.push((to.x, to.y));
        if points.len() > room {
            return None;
        }
        from = to;
    }
    points.iter().all(|p| p.0.is_finite() && p.1.is_finite()).then_some(points)
}

/// How many equal steps of its parameter keep the straight pieces of a cubic curve within `sag` of it: a piece stands off by at most an eighth of the square of the step times the greatest second
/// derivative, which is six times the greater of the two bends of the control points.
fn pieces_of(curve: &CubicBez, sag: f64) -> u32 {
    let bend = |a: Point, b: Point, c: Point| ((c - b) - (b - a)).hypot();
    let most = bend(curve.p0, curve.p1, curve.p2).max(bend(curve.p1, curve.p2, curve.p3));
    let pieces = (0.75 * most / sag).sqrt();
    (1..MOST_PIECES).find(|at| f64::from(*at) >= pieces).unwrap_or(MOST_PIECES)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/scene/curves/tests.rs"]
mod tests;
