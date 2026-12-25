//! A closed outline drawn without long spikes. The painter mitres every corner of a closed path, so where a line turns back on itself (two curves that meet head on) the
//! mitre reaches far out of the figure.

use egui::{Pos2, Shape, Stroke, Vec2};

/// The farthest a mitre may reach from its corner, in half widths of the line: a corner turning by more than about 151 degrees would be mitred farther.
pub(crate) const MITRE_LIMIT: f32 = 4.0;

/// `points` as a closed path in `stroke`. It is the painter's own closed path where no corner of it would be mitred farther than [`MITRE_LIMIT`]. Else the path is cut at
/// each such corner into open lines that end there, with a round dot at the corner. A point that repeats the one before it is left out: the painter makes points that are no
/// numbers of a path that starts with one point three times over.
pub(crate) fn closed_outline(mut points: Vec<Pos2>, stroke: Stroke) -> Shape {
    points.dedup();
    if sharp_corners(&points).is_empty() {
        return Shape::closed_line(points, stroke);
    }
    let mut ring = points;
    if ring.len() > 1 && ring.first() == ring.last() {
        ring.pop();
    }
    let corners = sharp_corners(&ring);
    let Some(&first) = corners.first() else { return Shape::closed_line(ring, stroke) };
    // The ring from the first sharp corner round to it again, cut after each corner that is sharp.
    let around: Vec<usize> = (first..=first.saturating_add(ring.len())).map(|at| at.checked_rem(ring.len()).unwrap_or(0)).collect();
    let mut shapes = Vec::new();
    let mut piece: Vec<Pos2> = Vec::new();
    for (step, &at) in around.iter().enumerate() {
        let Some(&point) = ring.get(at) else { continue };
        piece.push(point);
        // The last step is the first corner again, so every piece ends at a sharp corner.
        if step > 0 && corners.binary_search(&at).is_ok() {
            shapes.push(Shape::line(std::mem::replace(&mut piece, vec![point]), stroke));
        }
    }
    shapes.extend(corners.iter().filter_map(|&at| ring.get(at)).map(|&corner| Shape::circle_filled(corner, stroke.width * 0.5, stroke.color)));
    Shape::Vec(shapes)
}

/// The indexes of the corners of the closed path `points` that the painter would mitre farther than [`MITRE_LIMIT`], in order. The normals and the handling of a repeated
/// point are those of the painter's closed path: a point that repeats the one before it gives its neighbour's normal and makes no corner.
fn sharp_corners(points: &[Pos2]) -> Vec<usize> {
    if points.len() < 2 {
        return Vec::new();
    }
    let normal = |from: Pos2, to: Pos2| (to - from).normalized().rot90();
    // The mitre reaches one over the length of the mean of the two normals, in half widths.
    let least = 1.0 / (MITRE_LIMIT * MITRE_LIMIT);
    let mut sharp = Vec::new();
    let mut before = match (points.last(), points.first()) {
        (Some(&last), Some(&first)) => normal(last, first),
        _ => Vec2::ZERO,
    };
    for (at, (&point, &next)) in points.iter().zip(points.iter().cycle().skip(1)).enumerate() {
        let mut after = normal(point, next);
        if before == Vec2::ZERO {
            before = after;
        } else if after == Vec2::ZERO {
            after = before;
        }
        if before != Vec2::ZERO && ((before + after) * 0.5).length_sq() < least {
            sharp.push(at);
        }
        before = after;
    }
    sharp
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/window/widgets/closed_outline/tests.rs"]
pub(crate) mod tests;
