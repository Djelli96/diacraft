//! What is done to a container's items before they are grouped: a fill and a line drawn as two elements become one shape, and the runs a
//! writer set on one baseline as several `text` elements become one label. And the box of an item.

use kurbo::{Affine, BezPath, PathEl, Point, Rect, Shape as _, Vec2};

use super::scene::{Item, Letters, ShapeItem, TextItem};
use super::style::Anchor;
use super::text;

/// Whether `outer` holds all of `inner`.
pub(super) fn holds(outer: Rect, inner: Rect) -> bool {
    inner.x0 >= outer.x0 && inner.y0 >= outer.y0 && inner.x1 <= outer.x1 && inner.y1 <= outer.y1
}

/// The box of what an item paints, in viewport pixels; a label's is an estimate.
pub(super) fn bounds(item: &Item) -> Option<Rect> {
    measured(item, false)
}

/// The box of what an item paints, with each stroke at its widest under its element's map: the box a clip must hold to change nothing.
pub(super) fn clip_bounds(item: &Item) -> Option<Rect> {
    measured(item, true)
}

fn measured(item: &Item, widest: bool) -> Option<Rect> {
    match item {
        Item::Shape(s) => {
            let b = s.path.bounding_box();
            let Some(line) = &s.paint.line else { return Some(b) };
            let half = (if widest { line.widest } else { line.width }) / 2.0;
            let round = b.inflate(half, half);
            // `LineCap` 2: square caps, which reach past the ends of a line at a slant farther than half its width.
            Some(if line.cap == 2 { square_caps(&s.path, half, line.pattern != 1).map_or(round, |caps| round.union(caps)) } else { round })
        }
        Item::Text(t) => Some(text::bounds(t)),
        Item::Group(g) => g.items.iter().filter_map(|item| measured(item, widest)).reduce(|a, b| a.union(b)),
    }
}

/// The box of the corners of the square caps of `path`, `half` the width of its line: at each end of an open figure, half the width along the line
/// and half to each side. A dashed line has caps all along it, at any slant it takes, so its box is the most they can reach.
fn square_caps(path: &BezPath, half: f64, dashed: bool) -> Option<Rect> {
    if dashed {
        let reach = half * std::f64::consts::SQRT_2;
        return Some(path.bounding_box().inflate(reach, reach));
    }
    let mut room: Option<Rect> = None;
    let mut cap = |end: Point, inward: Option<Point>| {
        let Some(out) = inward.map(|from| end - from).filter(|v| v.hypot() > 0.0) else { return };
        let along = out / out.hypot();
        let across = Vec2::new(-along.y, along.x);
        for side in [across, -across] {
            let corner = end + (along + side) * half;
            room = Some(room.map_or(Rect::from_points(corner, corner), |r| r.union_pt(corner)));
        }
    };
    let mut figure = |points: &[Point], closed: bool| {
        let (false, Some(&first), Some(&last)) = (closed, points.first(), points.last()) else { return };
        cap(first, points.iter().copied().find(|p| *p != first));
        cap(last, points.iter().rev().copied().find(|p| *p != last));
    };
    // Each figure's points, the curves' control points among them, which give the slant at an end.
    let mut points = Vec::new();
    let mut closed = false;
    for el in path.elements() {
        match *el {
            PathEl::MoveTo(p) => {
                figure(&points, closed);
                points.clear();
                closed = false;
                points.push(p);
            }
            PathEl::LineTo(p) => points.push(p),
            PathEl::QuadTo(a, p) => points.extend([a, p]),
            PathEl::CurveTo(a, b, p) => points.extend([a, b, p]),
            PathEl::ClosePath => closed = true,
        }
    }
    figure(&points, closed);
    room
}

/// The box of all an item paints, in viewport pixels: [`clip_bounds`], with each stroke at its widest, and the tips of its mitred corners, which a
/// clip path cuts too.
pub(super) fn painted(item: &Item) -> Option<Rect> {
    match item {
        Item::Shape(s) => clip_bounds(item).map(|b| s.paint.line.as_ref().and_then(|line| line.corners).map_or(b, |tips| b.union(tips))),
        Item::Text(_) => clip_bounds(item),
        Item::Group(g) => g.items.iter().filter_map(painted).reduce(|a, b| a.union(b)),
    }
}

/// The box of what the mitred corners of `path` reach, `half` half the width of its line, mapped by `to_px`. A corner's tip is `half / sin(a / 2)`
/// from the corner, `a` the angle between its two sides; past `limit` times `half` it is a bevel, within half the width, or, when `cut`
/// (`miter-clip`), it ends at that distance. `None` when `path` has no such corner.
pub(super) fn corner_tips(path: &BezPath, half: f64, limit: f64, cut: bool, to_px: Affine) -> Option<Rect> {
    let mut room: Option<Rect> = None;
    // `u` is the way into the corner at `vertex`, `v` the way out of it, both of length one.
    let mut corner = |vertex: Point, u: Vec2, v: Vec2| {
        let apart = u - v;
        let length = apart.hypot();
        if length.is_nan() || length <= 1.0e-9 {
            return;
        }
        // The way the tip points, and the sine of half the angle between the sides.
        let along = apart / length;
        let sine = ((1.0 + u.dot(v)) / 2.0).clamp(0.0, 1.0).sqrt();
        let ends = if sine * limit >= 1.0 {
            let tip = vertex + along * (half / sine);
            [tip, tip]
        } else if cut && limit > sine {
            // Past the bevel, which is half the width times the sine from the corner.
            let cosine = (1.0 - sine * sine).sqrt();
            let reach = limit * half;
            if cosine.is_nan() || cosine <= 1.0e-9 {
                return;
            }
            let side = Vec2::new(-along.y, along.x) * ((half - reach * sine) / cosine).max(0.0);
            [vertex + along * reach + side, vertex + along * reach - side]
        } else {
            return;
        };
        for end in ends {
            let end = to_px * end;
            room = Some(room.map_or(Rect::from_points(end, end), |r| r.union_pt(end)));
        }
    };
    // Where the figure began, where the pen is, the way out of its beginning and the way into the pen.
    let (mut start, mut at) = (Point::ZERO, Point::ZERO);
    let (mut first, mut last): (Option<Vec2>, Option<Vec2>) = (None, None);
    for el in path.elements() {
        // The points of the segment after the one it starts at, and how many of the three it has.
        let (points, count, closes) = match *el {
            PathEl::MoveTo(p) => {
                (start, at, first, last) = (p, p, None, None);
                continue;
            }
            PathEl::LineTo(p) => ([p; 3], 1, false),
            PathEl::QuadTo(a, p) => ([a, p, p], 2, false),
            PathEl::CurveTo(a, b, p) => ([a, b, p], 3, false),
            PathEl::ClosePath => ([start; 3], 1, true),
        };
        let points: &[Point] = points.get(..count).unwrap_or_default();
        let from = at;
        at = points.last().copied().unwrap_or(from);
        // A segment's ways at its ends: toward the first point that is not on the start, and from the last that is not on the end. A segment
        // of no length has none and takes no part in a corner.
        let way = |a: Point, b: Point| Some(b - a).filter(|d| d.hypot() > 1.0e-9).map(|d| d / d.hypot());
        let out = points.iter().find_map(|p| way(from, *p));
        let into = std::iter::once(from).chain(points.iter().copied()).rev().find_map(|p| way(p, at));
        if let (Some(out), Some(into)) = (out, into) {
            match last {
                Some(u) => corner(from, u, out),
                None => first = Some(out),
            }
            last = Some(into);
        }
        if closes {
            if let (Some(u), Some(v)) = (last, first) {
                corner(start, u, v);
            }
            (first, last) = (None, None);
        }
    }
    room
}

/// Whether the item paints a line.
pub(super) fn stroked(item: &Item) -> bool {
    match item {
        Item::Shape(s) => s.paint.line.is_some(),
        Item::Text(_) => false,
        Item::Group(g) => g.items.iter().any(stroked),
    }
}

/// The box of the items' geometry, without what strokes paint round it, in the units `to_units` takes viewport pixels to; a label's is an estimate.
pub(super) fn geometry_box(items: &[Item], to_units: Affine) -> Option<Rect> {
    items
        .iter()
        .filter_map(|item| match item {
            Item::Shape(s) => Some((to_units * s.path.clone()).bounding_box()),
            Item::Text(t) => Some(to_units.transform_rect_bbox(text::bounds(t))),
            Item::Group(g) => geometry_box(&g.items, to_units),
        })
        .reduce(|a, b| a.union(b))
}

/// A fill alone followed by the same outline as a line alone: one shape draws both, in the same order.
fn pair(fill: &ShapeItem, line: &ShapeItem) -> bool {
    fill.paint.fill.is_some()
        && fill.paint.line.is_none()
        && line.paint.fill.is_none()
        && line.paint.line.is_some()
        && fill.path == line.path
        && fill.ellipse == line.ellipse
        && fill.axes == line.axes
        && (line.alt == fill.alt || line.alt == Default::default())
}

/// Whether `next` carries on the line of `first`: both placed letter by letter on one baseline with one frame, the next one starting
/// just past the first one's last letter.
fn carries_on(first: &TextItem, next: &TextItem) -> bool {
    let (Some(before), Some(after)) = (first.letters, next.letters) else { return false };
    if !(before.several || after.several) {
        return false;
    }
    if first.lines.len() != 1 || next.lines.len() != 1 || first.axes != next.axes || first.right_to_left != next.right_to_left {
        return false;
    }
    if first.anchor != Anchor::Start || next.anchor != Anchor::Start || first.alt != next.alt {
        return false;
    }
    let size = next.lines.iter().flat_map(|l| l.runs.iter()).map(|r| r.size).fold(0.0, f64::max);
    let x = first.axes.x;
    let length = x.hypot();
    if !(length > 0.0 && size > 0.0) {
        return false;
    }
    let unit = x / length;
    let step: Vec2 = next.origin - first.origin;
    let (along, across) = (step.dot(unit), unit.cross(step));
    let end = (before.end - first.origin.to_vec2().dot(unit)).max(0.0);
    across.abs() < 0.01 * size && along >= end && along <= end + 1.2 * size
}

/// The items, with the pairs of a fill and a line and the runs of one line joined.
pub(super) fn merge(items: Vec<Item>) -> Vec<Item> {
    let mut out: Vec<Item> = Vec::with_capacity(items.len());
    for item in items {
        let merged = match (out.last_mut(), &item) {
            (Some(Item::Shape(first)), Item::Shape(next)) if pair(first, next) => {
                first.paint.line = next.paint.line.clone();
                true
            }
            (Some(Item::Text(first)), Item::Text(next)) if carries_on(first, next) => {
                if let (Some(line), Some(more)) = (first.lines.first_mut(), next.lines.first()) {
                    line.runs.extend(more.runs.iter().cloned());
                }
                first.letters = next.letters.map(|l| Letters { several: true, ..l });
                true
            }
            _ => false,
        };
        if !merged {
            out.push(item);
        }
    }
    out
}
