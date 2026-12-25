//! What an end of the leg goes onto.

use kurbo::{BezPath, Line, ParamCurve, ParamCurveNearest, Point};

use super::{P, point};

/// How close, in drawing units, a place on a curve is found to the nearest one: far below what a drawing shows, and what a rounded sum can tell apart.
const NEAREST_ACCURACY: f64 = 1.0e-9;

/// What an end of the leg goes onto.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Edge<'a> {
    /// The box: the end stays on its side.
    Box,
    /// The paths the shape draws, on the page, in drawing units.
    Paths(&'a [BezPath]),
}

impl Edge<'_> {
    /// Where the line from `from`, a place inside the shape, to `toward` leaves the outline: the crossing nearest `toward` on the way there, else the
    /// farthest past it, as where the two shapes overlap. `corners` are the box's. `None` where the two places are one and where the line meets nothing.
    pub(crate) fn exit(self, corners: &[P; 4], from: P, toward: P) -> Option<P> {
        let [first, rest @ ..] = corners;
        let mut frame = BezPath::new();
        frame.move_to(point(*first));
        rest.iter().for_each(|corner| frame.line_to(point(*corner)));
        frame.close_path();
        let paths = match self {
            Edge::Box => std::slice::from_ref(&frame),
            Edge::Paths(paths) => paths,
        };
        let way = (toward.0 - from.0, toward.1 - from.1);
        let length = way.0.hypot(way.1);
        if !(length.is_finite() && length > NEAREST_ACCURACY) {
            return None;
        }
        // A line long enough to leave the shape: past the other place and past the box's corners.
        let reach = 2.0 * corners.iter().map(|c| (c.0 - from.0).hypot(c.1 - from.1)).fold(length, f64::max);
        let unit = (way.0 / length, way.1 / length);
        let line = Line::new(point(from), point((from.0 + unit.0 * reach, from.1 + unit.1 * reach)));
        let (mut within, mut past) = (None::<f64>, None::<f64>);
        for hit in paths.iter().flat_map(BezPath::segments).flat_map(|piece| piece.intersect_line(line)) {
            let at = hit.line_t * reach;
            let best = if at <= length + NEAREST_ACCURACY { &mut within } else { &mut past };
            *best = Some(best.map_or(at, |other| other.max(at)));
        }
        let at = within.or(past)?;
        Some((from.0 + unit.0 * at, from.1 + unit.1 * at)).filter(|p| p.0.is_finite() && p.1.is_finite())
    }

    /// The point of the outline nearest `toward` (for an end glued to the whole of a shape that has no connection point): `None` for the box, which has no paths to
    /// look at, and for an outline that gives no place with numbers.
    pub(crate) fn nearest(self, toward: P) -> Option<P> {
        let Edge::Paths(paths) = self else { return None };
        if !(toward.0.is_finite() && toward.1.is_finite()) {
            return None;
        }
        let to = point(toward);
        let mut best: Option<(f64, Point)> = None;
        for piece in paths.iter().flat_map(BezPath::segments) {
            let near = piece.nearest(to, NEAREST_ACCURACY);
            if best.is_none_or(|(least, _)| near.distance_sq < least) {
                best = Some((near.distance_sq, piece.eval(near.t)));
            }
        }
        best.map(|(_, at)| (at.x, at.y)).filter(|at| at.0.is_finite() && at.1.is_finite())
    }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/draw/connect/slant_glue/on_outline/edge/tests.rs"]
mod tests;
