//! A one-dimensional shape whose geometry is not the plain line, written as the polyline it draws.
//!
//! A segment is a `draw:line` of its two ends when its `Geometry` is the line between them ([`super::shapes`]'s `is_line_outline`). A segment whose geometry is its own (the Comm-link's
//! zigzag, the Self Message's loop: masters of the `Fixed1D` kind, whose geometry is not a route and which a reroute leaves alone) was written as that line too, with the geometry carried in
//! DiaCraft's data alone, so that another program drew a straight line where DiaCraft draws a zigzag. **It is written as the outline it draws**: a `draw:polyline` of the points of the
//! geometry on the page, or a `draw:path` when a row is a curve, with the style of the segment (its stroke, its dash, its line ends) as a line has them.
//!
//! * **The place.** The rows of the section are in the segment's own frame (its x along the line from its pin, its y across it): [`segs_of`] takes them to the page by the map of the shape's
//!   frame cells (`own::local_to_parent`, the same map the renderer draws them by) and of the groups around it, so a pin that is not the middle of the ends, a turn and a flip are the
//!   shape's own. The page is measured from its top left in hundredths of a millimetre, as LibreOffice writes a polyline, and [`placed`] gives the box of the outline in those units, the
//!   `svg:viewBox` of that box (`0 0 w h`), and the data (`draw:points` or `svg:d`) in it, each point a whole number as the format asks.
//! * **Only a segment glued at no end**. A polyline has no glue another program keeps: LibreOffice left the end of a Comm-link where it was when a rectangle it was glued to in
//!   DiaCraft moved. A segment of this kind that is glued at an end is a `draw:connector` of the type `line` glued to its shapes, with these points as its path and the geometry in DiaCraft's data
//!   (`Editor::connector_text`); LibreOffice routes it its own way and keeps it glued.
//! * **Arcs and areas** (the General lines Center Drag Circle, 1-D double and Partial layer 1 to 4 were written as a straight `draw:line`). An `ArcTo`, an
//!   `EllipticalArcTo` and a lone `Ellipse` are the arcs DiaCraft draws for them ([`diacraft_geom::circular_arc`] and [`diacraft_geom::elliptical_arc`], the renderer's own arithmetic, with
//!   its fall-backs to the chord), written as cubic curves (`C` in `svg:d`) of at most an eighth of a turn each, **cut where the arc turns on the page** (its leftmost,
//!   rightmost, lowest and highest points), so that the box of the control points is the box of the curve, which is the box another program puts at the frame (LibreOffice moves an
//!   outline whose box does not start at the view box's corner). A section that fills (`NoFill` 0) and is closed (its end within `CLOSED_TOLERANCE` of its start) is a `draw:path`
//!   closed with `Z`, which another program fills with the style's fill, as DiaCraft fills the section; one that fills and is open (filled as if closed and stroked open) has no form
//!   in the markup.
//! * **What is not written so** is written as before, a `draw:line` and the geometry in DiaCraft's data: a geometry of more than one section, of a row that is no line, cubic curve or arc,
//!   of a section that fills and is open, has no line or no show, of one row or fewer, and one whose box has no width or no height (every point on a line level with an axis: a view box of
//!   no size is no view box).
//! * **What the reader gives back** is the polyline as a 2-D shape of its box; DiaCraft's data carries the segment's frame over it (the ends, the pose they work out, the geometry), as
//!   `native::Frame::Segment` says, so that a read gives the same shape back and a polyline another program changed is told by its box (`ext::tier3`).

use std::f64::consts::{FRAC_PI_4, PI, TAU};

use diacraft_doc::{Row, Section, Sheet};
use diacraft_geom::kurbo::{Point, Size};
use diacraft_geom::{ArcFallback, circular_arc, elliptical_arc, is_closed};

use super::own;
use super::route::{Seg, control_points, hundredths};
use crate::read::Affine;

/// The cells a plain outline's section holds: its five flags. A section with any other cell of its own is not one whose form a polyline says whole.
const FLAGS: [&str; 5] = ["NoFill", "NoLine", "NoShow", "NoSnap", "NoQuickDrag"];

/// The most radians one cubic of an arc covers: an eighth of a turn, which leaves the exact arc by at most 4.2E-6 of its radius (2.7E-4 for a quarter turn, falling with the sixth power of
/// the angle), below the hundredth of a millimetre the file holds for any arc under 2 metres across.
const MOST_PIECE: f64 = FRAC_PI_4;

/// The most cubics one arc row is written as: a full turn is eight eighths, and the four turns of its box cut at most four of them again.
const MOST_PIECES: usize = 16;

/// An outline of a segment, on the page: its segments, and whether it is a closed area that fills (a `draw:path` closed with `Z`). See the module documentation.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Outline {
    pub segs: Vec<Seg>,
    /// The path closes with `Z`: the section fills (`NoFill` 0) and the outline is closed, its last point its first; or it is a full ellipse, which has no ends.
    pub filled: bool,
}

/// The number a flag of `section` holds (`false` for none): `None` for a cell that is no flag of the five, or that holds no number.
fn flag(section: &Section, name: &str) -> Option<bool> {
    match section.cells.get(name) {
        None => Some(false),
        Some(cell) => cell.value.as_ref()?.number().filter(|n| n.is_finite()).map(|n| n == 1.0),
    }
}

/// Whether the section is a stroked outline that is shown, and whether it fills: `NoLine` and `NoShow` 0 (or none), and no cell of its own but the flags. `Some(true)` for `NoFill` 0 (or
/// none: a section fills unless it says not), `Some(false)` for `NoFill` 1.
fn plain_flags(section: &Section) -> Option<bool> {
    if section.cells.keys().any(|name| !FLAGS.contains(&name.as_str())) {
        return None;
    }
    // (A flag that is not a number is none: `flag` is `None`.)
    let (no_fill, line, shown) = (flag(section, "NoFill")?, flag(section, "NoLine")?, flag(section, "NoShow")?);
    (!line && !shown && flag(section, "NoSnap").is_some() && flag(section, "NoQuickDrag").is_some()).then_some(!no_fill)
}

/// The outline of the segment whose own sheet is `sheet`, on the page (inches, y up), as segments of a path: the rows of its one `Geometry` section taken through the map of the shape's frame
/// and of `outer`, the groups around it. `None` for a geometry this writer does not say (the module documentation). Each row is a step of `steps`, counted before it is looked at.
pub(crate) fn segs_of(sheet: &Sheet, outer: &Affine, steps: &mut u64) -> Option<Vec<Seg>> {
    outline_of(sheet, outer, steps).map(|outline| outline.segs)
}

/// [`segs_of`] with whether the outline is a closed area that fills ([`Outline::filled`]): the last point of a filled one is its first, exactly.
pub(crate) fn outline_of(sheet: &Sheet, outer: &Affine, steps: &mut u64) -> Option<Outline> {
    let mut found = sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry");
    let section = found.next()?;
    if found.next().is_some() || section.ix != Some(0) {
        return None;
    }
    let fills = plain_flags(section)?;
    let map = own::compose(outer, &own::local_to_parent(sheet)?);
    // The frame's size, which the fall-backs of an arc read (an `ArcTo` whose chord is rounding noise, an `EllipticalArcTo` of ratio 0 on a frame of no height).
    let size = Size::new(own::cell_number(sheet, "Width")?, own::cell_number(sheet, "Height")?);
    *steps = steps.saturating_add(section.rows.len() as u64);
    let mut out: Vec<Seg> = Vec::new();
    out.try_reserve(section.rows.len()).ok()?;
    // The first point and the pen, in the shape's own frame: an arc is worked out there, as the renderer works it out.
    let (mut first, mut pen) = (Point::ZERO, Point::ZERO);
    let mut closed = false;
    let mut whole_ellipse = false;
    for (i, row) in section.rows.iter().enumerate() {
        if row.del {
            return None;
        }
        let at = |name: &str| number_of(row, name);
        let end = Point::new(at("X")?, at("Y")?);
        match (row.row_type.as_deref(), i) {
            (Some("MoveTo"), 0) => {
                out.push(Seg::Move(map.apply(end.x, end.y)));
                first = end;
            }
            (Some("LineTo"), 1..) => out.push(Seg::Line(map.apply(end.x, end.y))),
            (Some("NURBSTo"), 1..) => {
                let [x1, y1, x2, y2] = control_points(row)?;
                out.push(Seg::Curve(map.apply(x1, y1), map.apply(x2, y2), map.apply(end.x, end.y)));
            }
            (Some("ArcTo"), 1..) => match circular_arc(pen, end, at("A")?, size) {
                Ok(arc) => {
                    let circle = Conjugate { centre: arc.center, u: (arc.radius, 0.0), v: (0.0, arc.radius) };
                    arc_pieces(&circle.on(&map), (arc.start_angle, arc.sweep), (map.apply(pen.x, pen.y), map.apply(end.x, end.y)), &mut out)?;
                }
                // (A sum that overflows is drawn as the chord with a warning: no outline says that.)
                Err(ArcFallback::Overflow) => return None,
                Err(_) => out.push(Seg::Line(map.apply(end.x, end.y))),
            },
            (Some("EllipticalArcTo"), 1..) => {
                let (mid, angle, ratio) = (Point::new(at("A")?, at("B")?), at("C")?, at("D")?);
                match elliptical_arc(pen, mid, end, angle, ratio) {
                    Ok(arc) => {
                        let (sin, cos) = arc.rotation.sin_cos();
                        let ellipse =
                            Conjugate { centre: arc.center, u: (cos * arc.radii.x, sin * arc.radii.x), v: (-sin * arc.radii.y, cos * arc.radii.y) };
                        arc_pieces(&ellipse.on(&map), (arc.start_angle, arc.sweep), (map.apply(pen.x, pen.y), map.apply(end.x, end.y)), &mut out)?;
                    }
                    Err(ArcFallback::Overflow) => return None,
                    // A ratio of 0 on a frame of no width or no height is the way to the middle point and on to the end; on any other frame the chord.
                    Err(ArcFallback::Ratio) if ratio == 0.0 && (size.width == 0.0 || size.height == 0.0) => {
                        out.push(Seg::Line(map.apply(mid.x, mid.y)));
                        out.push(Seg::Line(map.apply(end.x, end.y)));
                    }
                    Err(_) => out.push(Seg::Line(map.apply(end.x, end.y))),
                }
            }
            // A lone `Ellipse` is a closed path of its own, from its first point toward its second, a full turn.
            (Some("Ellipse"), 0) if section.rows.len() == 1 => {
                let (a, c) = (Point::new(at("A")?, at("B")?), Point::new(at("C")?, at("D")?));
                let ellipse = Conjugate { centre: end, u: (a.x - end.x, a.y - end.y), v: (c.x - end.x, c.y - end.y) };
                let start = map.apply(a.x, a.y);
                out.push(Seg::Move(start));
                arc_pieces(&ellipse.on(&map), (0.0, TAU), (start, start), &mut out)?;
                closed = true;
                whole_ellipse = true;
                continue;
            }
            _ => return None,
        }
        pen = end;
    }
    let closed = closed || (out.len() >= 2 && is_closed(first, pen));
    if fills && !closed {
        return None;
    }
    if fills {
        // The last point is the first, to the last digit, so that the closing `Z` draws no side of its own and the reader adds no row for it.
        let start = match out.first() {
            Some(Seg::Move(p)) => *p,
            _ => return None,
        };
        match out.last_mut() {
            Some(Seg::Line(p) | Seg::Curve(_, _, p)) => *p = start,
            _ => return None,
        }
    }
    // (A full ellipse has no ends: it is closed whether it fills or not, CodeRabbit s3-05 #16.)
    (out.len() >= 2).then_some(Outline { segs: out, filled: fills || whole_ellipse })
}

/// The number the cell `name` of `row` holds, when it is a finite one.
fn number_of(row: &Row, name: &str) -> Option<f64> {
    row.cells.get(name).and_then(|cell| cell.value.as_ref()?.number()).filter(|v| v.is_finite())
}

/// An ellipse as a centre and two conjugate half-diameters: the point at the parameter `t` is `centre + u cos t + v sin t` (the form of the renderer's arcs).
#[derive(Clone, Copy, Debug)]
struct Conjugate {
    centre: Point,
    u: (f64, f64),
    v: (f64, f64),
}

/// [`Conjugate`] on the page: the centre and the two half-diameters taken through the shape's map, so that the parameter of a point is the same.
#[derive(Clone, Copy, Debug)]
struct PageEllipse {
    centre: (f64, f64),
    u: (f64, f64),
    v: (f64, f64),
}

impl Conjugate {
    /// The ellipse taken through `map`: an affine map takes an ellipse to an ellipse, and its half-diameters through its linear part.
    fn on(&self, map: &Affine) -> PageEllipse {
        let linear = |(x, y): (f64, f64)| (map.a * x + map.c * y, map.b * x + map.d * y);
        PageEllipse { centre: map.apply(self.centre.x, self.centre.y), u: linear(self.u), v: linear(self.v) }
    }
}

impl PageEllipse {
    fn point(&self, t: f64) -> (f64, f64) {
        let (s, c) = t.sin_cos();
        (self.centre.0 + self.u.0 * c + self.v.0 * s, self.centre.1 + self.u.1 * c + self.v.1 * s)
    }

    /// The derivative of [`Self::point`] by `t`.
    fn tangent(&self, t: f64) -> (f64, f64) {
        let (s, c) = t.sin_cos();
        (self.v.0 * c - self.u.0 * s, self.v.1 * c - self.u.1 * s)
    }
}

/// The cubics of the arc of `ellipse` from the parameter `from` through `sweep` radians into `out`, from `first` (the pen, on the page) to `last` (the row's end), which they leave and reach
/// exactly. **The arc is cut where it turns on the page** (where the derivative of x or of y is 0), and each piece again into equal ones of at most [`MOST_PIECE`]; each is the cubic whose
/// arms are `4/3 tan(angle / 4)` of the tangent at its ends. `None` for numbers that are not finite.
fn arc_pieces(ellipse: &PageEllipse, (from, sweep): (f64, f64), (first, last): ((f64, f64), (f64, f64)), out: &mut Vec<Seg>) -> Option<()> {
    if !(from.is_finite() && sweep.is_finite() && sweep.abs() <= TAU + 1e-9) {
        return None;
    }
    let to = from + sweep;
    let (lo, hi) = (from.min(to), from.max(to));
    // The parameters at which x, and y, turn: `-u sin t + v cos t = 0`, at `atan2(v, u)` and half a turn on.
    let mut cuts: Vec<f64> = Vec::with_capacity(8);
    for base in [ellipse.v.0.atan2(ellipse.u.0), ellipse.v.1.atan2(ellipse.u.1)] {
        if !base.is_finite() {
            return None;
        }
        for half in [0.0, PI] {
            let turn = base + half;
            // The first `turn + k 2 pi` above `lo`, then each one on while it is below `hi` (a sweep of at most a turn holds at most two).
            let mut t = turn + ((lo - turn) / TAU).ceil() * TAU;
            for _ in 0..3 {
                if t > lo + 1e-12 && t < hi - 1e-12 {
                    cuts.push(t);
                }
                t += TAU;
            }
        }
    }
    cuts.sort_by(f64::total_cmp);
    if sweep < 0.0 {
        cuts.reverse();
    }
    let mut stops: Vec<f64> = Vec::with_capacity(cuts.len() + 2);
    stops.push(from);
    stops.extend(cuts.iter().copied().filter(|t| (t - from).abs() > 1e-12 && (t - to).abs() > 1e-12));
    stops.push(to);
    stops.dedup_by(|a, b| (*a - *b).abs() <= 1e-12);
    // Each stretch between two stops, in equal pieces of at most `MOST_PIECE`.
    let mut params: Vec<f64> = Vec::with_capacity(MOST_PIECES + 1);
    params.push(from);
    for pair in stops.windows(2) {
        let [a, b] = [*pair.first()?, *pair.get(1)?];
        let count = ((b - a).abs() / MOST_PIECE).ceil().clamp(1.0, MOST_PIECES as f64) as usize;
        for k in 1..=count {
            params.push(a + (b - a) * k as f64 / count as f64);
        }
    }
    if params.len() > MOST_PIECES + 1 {
        return None;
    }
    out.try_reserve(params.len()).ok()?;
    let mut at = first;
    let pieces = params.len().saturating_sub(1);
    for (k, pair) in params.windows(2).enumerate() {
        let [t0, t1] = [*pair.first()?, *pair.get(1)?];
        let arm = 4.0 / 3.0 * ((t1 - t0) / 4.0).tan();
        let next = if k + 1 == pieces { last } else { ellipse.point(t1) };
        let (d0, d1) = (ellipse.tangent(t0), ellipse.tangent(t1));
        let c1 = (at.0 + d0.0 * arm, at.1 + d0.1 * arm);
        let c2 = (next.0 - d1.0 * arm, next.1 - d1.1 * arm);
        if ![c1.0, c1.1, c2.0, c2.1, next.0, next.1].iter().all(|v| v.is_finite()) {
            return None;
        }
        out.push(Seg::Curve(c1, c2, next));
        at = next;
    }
    Some(())
}

/// An outline placed on a page: its box and its data, in hundredths of a millimetre.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Placed {
    /// The box's left and top edges, from the page's top left.
    pub left: i64,
    pub top: i64,
    /// The box's size: both more than 0.
    pub width: i64,
    pub height: i64,
    /// `draw:points` (a polyline), or `svg:d` (a path), in the view box: from the corner of the box, each coordinate a whole number.
    pub data: String,
    /// `svg:viewBox`: `0 0 <width> <height>`.
    pub view_box: String,
    /// The data is a path's: a row was a curve.
    pub path: bool,
}

/// The outline `route` (inches, y up) placed on a page `height` inches high, **a `draw:path` closed with `Z` when `closed`** (an area that fills: [`Outline::filled`]). `None` for a route that
/// does not begin with its one move, for a point that cannot be written (not a number, or past what a path can hold), and for a box with no width or no height. **A curve's box is the box of
/// its control points** (a view box maps the box to the frame whatever it is, so the outline draws as it is; another program that saves the file makes the box of the curve's own extent, and
/// the fingerprint of the data then tells the file as changed; an arc is cut where it turns on the page, so that the two boxes are one: [`outline_of`]).
pub(crate) fn placed(route: &[Seg], closed: bool, height: f64) -> Option<Placed> {
    if route.len() < 2 || !matches!(route.first(), Some(Seg::Move(_))) {
        return None;
    }
    // Every point in order, the control points of a curve among them: the box is theirs.
    let mut points: Vec<(i64, i64)> = Vec::new();
    points.try_reserve(route.len().saturating_mul(3)).ok()?;
    let mut path = closed;
    for (i, seg) in route.iter().enumerate() {
        match *seg {
            Seg::Move(p) if i == 0 => points.push(hundredths(p, height)?),
            Seg::Move(_) => return None,
            Seg::Line(p) => points.push(hundredths(p, height)?),
            Seg::Curve(a, b, p) => {
                path = true;
                for q in [a, b, p] {
                    points.push(hundredths(q, height)?);
                }
            }
        }
    }
    let first = *points.first()?;
    let (mut lo, mut hi) = (first, first);
    for p in &points {
        lo = (lo.0.min(p.0), lo.1.min(p.1));
        hi = (hi.0.max(p.0), hi.1.max(p.1));
    }
    let (width, box_height) = (hi.0.checked_sub(lo.0)?, hi.1.checked_sub(lo.1)?);
    if width <= 0 || box_height <= 0 {
        return None;
    }
    // Each point from the corner of the box.
    let mut next = points.iter().map(|p| Some((p.0.checked_sub(lo.0)?, p.1.checked_sub(lo.1)?)));
    let mut data = String::new();
    if path {
        for seg in route {
            let mut take = || next.next().flatten();
            match seg {
                Seg::Move(_) => {
                    let p = take()?;
                    data.push_str(&format!("M {} {}", p.0, p.1));
                }
                Seg::Line(_) => {
                    let p = take()?;
                    data.push_str(&format!(" L {} {}", p.0, p.1));
                }
                Seg::Curve(..) => {
                    let (a, b, p) = (take()?, take()?, take()?);
                    data.push_str(&format!(" C {} {} {} {} {} {}", a.0, a.1, b.0, b.1, p.0, p.1));
                }
            }
        }
        if closed {
            data.push_str(" Z");
        }
    } else {
        for item in next {
            let p = item?;
            if !data.is_empty() {
                data.push(' ');
            }
            data.push_str(&format!("{},{}", p.0, p.1));
        }
    }
    Some(Placed { left: lo.0, top: lo.1, width, height: box_height, data, view_box: format!("0 0 {width} {box_height}"), path })
}

/// The box of every point of `route`, control points of a curve among them, in the route's own units: `[left, bottom, right, top]` (the least and the greatest of each coordinate), or
/// `None` for a route with no point or one that holds a point that is no number.
pub(crate) fn extent(route: &[Seg]) -> Option<[f64; 4]> {
    let mut found: Option<[f64; 4]> = None;
    for seg in route {
        let (points, count) = match seg {
            Seg::Move(p) | Seg::Line(p) => ([*p; 3], 1),
            Seg::Curve(a, b, p) => ([*a, *b, *p], 3),
        };
        for &(x, y) in points.iter().take(count) {
            if !(x.is_finite() && y.is_finite()) {
                return None;
            }
            found = Some(match found {
                None => [x, y, x, y],
                Some([x0, y0, x1, y1]) => [x0.min(x), y0.min(y), x1.max(x), y1.max(y)],
            });
        }
    }
    found
}

/// The end of each segment of `route`: the point a move or a line goes to, and the one a curve ends at.
pub(crate) fn ends_of(route: &[Seg]) -> Vec<(f64, f64)> {
    route
        .iter()
        .map(|seg| match seg {
            Seg::Move(p) | Seg::Line(p) | Seg::Curve(_, _, p) => *p,
        })
        .collect()
}

/// A length of `hundredths` hundredths of a millimetre, in inches.
pub(crate) fn inches(hundredths: i64) -> f64 {
    hundredths as f64 / super::route::HUNDREDTHS_PER_INCH
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use diacraft_doc::{Cell, CellName, Value};

    use super::*;

    fn number(sheet: &mut Sheet, name: &str, v: f64) {
        sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_number(v).unwrap()));
    }

    fn row(kind: &str, ix: u32, x: f64, y: f64) -> Row {
        let mut r = Row { row_type: Some(Arc::from(kind)), ix: Some(ix), ..Row::default() };
        r.cells.insert(CellName::new("X"), Cell::constant(Value::from_number(x).unwrap()));
        r.cells.insert(CellName::new("Y"), Cell::constant(Value::from_number(y).unwrap()));
        r
    }

    /// A segment from (3.25, 3) to (4.75, 3) whose pin is the middle of its ends, with `rows` (in its own frame) as its one `Geometry` section.
    fn segment(rows: Vec<Row>, cells: &[(&str, f64)]) -> Sheet {
        let mut sheet = Sheet::default();
        for (name, v) in
            [("BeginX", 3.25), ("BeginY", 3.0), ("EndX", 4.75), ("EndY", 3.0), ("PinX", 4.0), ("PinY", 3.0), ("Width", 1.5), ("Height", 0.0)]
        {
            number(&mut sheet, name, v);
        }
        number(&mut sheet, "LocPinX", 0.75);
        number(&mut sheet, "LocPinY", 0.0);
        let mut section = Section::new("Geometry", Some(0));
        for (name, v) in cells {
            section.cells.insert(CellName::new(name), Cell::constant(Value::from_number(*v).unwrap()));
        }
        section.rows = rows.into_iter().map(Arc::new).collect();
        sheet.sections.push(Arc::new(section));
        sheet
    }

    const OPEN: [(&str, f64); 1] = [("NoFill", 1.0)];

    fn zigzag() -> Vec<Row> {
        vec![
            row("MoveTo", 1, 0.0, 0.0),
            row("LineTo", 2, 0.3, 0.1),
            row("LineTo", 3, 0.6, -0.1),
            row("LineTo", 4, 0.9, 0.1),
            row("LineTo", 5, 1.2, -0.1),
            row("LineTo", 6, 1.5, 0.0),
        ]
    }

    /// The zigzag of a Comm-link is a polyline of six points from the corner of its box, on a page 8.5 inches high.
    #[test]
    fn the_zigzag_is_a_polyline_in_hundredths_of_a_millimetre_from_the_corner_of_its_box() {
        let sheet = segment(zigzag(), &OPEN);
        let mut steps = 0;
        let segs = segs_of(&sheet, &Affine::IDENTITY, &mut steps).unwrap();
        assert_eq!(steps, 6, "a step for each row");
        let placed = placed(&segs, false, 8.5).unwrap();
        assert_eq!(placed.data, "0,254 762,0 1524,508 2286,0 3048,508 3810,254");
        assert_eq!(placed.view_box, "0 0 3810 508");
        assert_eq!((placed.left, placed.top, placed.width, placed.height), (8255, 13716, 3810, 508));
        assert!(!placed.path);
        assert!((inches(placed.left) - 3.25).abs() < 1e-9);
    }

    /// A pin that is not the middle, and a turn, are the shape's own: the points go through the map of its frame cells.
    #[test]
    fn the_points_follow_the_pin_the_turn_and_the_groups_around() {
        // Turned a quarter turn about its pin: the line runs up the page from (4, 2.25) to (4, 3.75).
        let sheet = segment(zigzag(), &[("NoFill", 1.0)]);
        let mut turned = sheet.clone();
        number(&mut turned, "Angle", std::f64::consts::FRAC_PI_2);
        let segs = segs_of(&turned, &Affine::IDENTITY, &mut 0).unwrap();
        let first = match segs.first() {
            Some(Seg::Move(p)) => *p,
            other => panic!("{other:?}"),
        };
        assert!((first.0 - 4.0).abs() < 1e-9 && (first.1 - 2.25).abs() < 1e-9, "{first:?}");
        // A group around it that shifts the page by (1, 2) moves every point by that.
        let outer = Affine { e: 1.0, f: 2.0, ..Affine::IDENTITY };
        let shifted = segs_of(&sheet, &outer, &mut 0).unwrap();
        let plain = segs_of(&sheet, &Affine::IDENTITY, &mut 0).unwrap();
        for (a, b) in shifted.iter().zip(plain.iter()) {
            match (a, b) {
                (Seg::Line(p) | Seg::Move(p), Seg::Line(q) | Seg::Move(q)) => {
                    assert!((p.0 - q.0 - 1.0).abs() < 1e-9 && (p.1 - q.1 - 2.0).abs() < 1e-9)
                }
                other => panic!("{other:?}"),
            }
        }
    }

    /// What is not a stroked outline of lines and cubics is not written as one: more than one section, a row that is no line, a section that fills, or has no line, is not shown or has a
    /// cell of its own, a deleted row, a row that holds no number, one row, and a section that is not the first.
    #[test]
    fn a_geometry_the_writer_does_not_say_is_none() {
        let ok = |sheet: &Sheet| segs_of(sheet, &Affine::IDENTITY, &mut 0).is_some();
        assert!(ok(&segment(zigzag(), &OPEN)));
        assert!(!ok(&segment(zigzag(), &[])), "no NoFill: the section fills");
        assert!(!ok(&segment(zigzag(), &[("NoFill", 0.0)])), "NoFill 0");
        assert!(!ok(&segment(zigzag(), &[("NoFill", 1.0), ("NoLine", 1.0)])), "no line");
        assert!(!ok(&segment(zigzag(), &[("NoFill", 1.0), ("NoShow", 1.0)])), "not shown");
        assert!(!ok(&segment(zigzag(), &[("NoFill", 1.0), ("Extra", 1.0)])), "a cell of its own");
        assert!(ok(&segment(zigzag(), &[("NoFill", 1.0), ("NoSnap", 1.0), ("NoQuickDrag", 0.0)])), "the flags that draw nothing differently");
        let mut gone = zigzag();
        gone[2].del = true;
        assert!(!ok(&segment(gone, &OPEN)), "a deleted row");
        let mut arc = zigzag();
        arc[3].row_type = Some(Arc::from("ArcTo"));
        assert!(!ok(&segment(arc, &OPEN)), "an arc");
        let mut line_first = zigzag();
        line_first[0].row_type = Some(Arc::from("LineTo"));
        assert!(!ok(&segment(line_first, &OPEN)), "a line first");
        assert!(!ok(&segment(vec![row("MoveTo", 1, 0.0, 0.0)], &OPEN)), "one row");
        let mut empty = zigzag();
        empty[1].cells = Default::default();
        assert!(!ok(&segment(empty, &OPEN)), "a row that holds no number");
        let mut second = segment(zigzag(), &OPEN);
        let mut other = Section::new("Geometry", Some(1));
        other.cells.insert(CellName::new("NoFill"), Cell::constant(Value::from_number(1.0).unwrap()));
        second.sections.push(Arc::new(other));
        assert!(!ok(&second), "two sections");
        let mut ix = segment(zigzag(), &OPEN);
        let mut moved = (*ix.sections[0]).clone();
        moved.ix = Some(1);
        ix.sections = vec![Arc::new(moved)];
        assert!(!ok(&ix), "a section that is not the first");
    }

    /// An outline with no width or no height has no view box, and one point is no outline.
    #[test]
    fn a_box_of_no_size_is_none() {
        let level = [Seg::Move((1.0, 1.0)), Seg::Line((2.0, 1.0)), Seg::Line((3.0, 1.0))];
        assert_eq!(placed(&level, false, 8.0), None, "every point on one level");
        let plumb = [Seg::Move((1.0, 1.0)), Seg::Line((1.0, 2.0))];
        assert_eq!(placed(&plumb, false, 8.0), None, "every point in one column");
        assert_eq!(placed(&[Seg::Move((1.0, 1.0))], false, 8.0), None, "one point");
        assert_eq!(placed(&[], false, 8.0), None);
        assert_eq!(placed(&[Seg::Line((1.0, 1.0)), Seg::Line((2.0, 2.0))], false, 8.0), None, "not begun with a move");
        assert_eq!(placed(&[Seg::Move((1.0, 1.0)), Seg::Move((2.0, 2.0))], false, 8.0), None, "a second move");
        assert_eq!(placed(&[Seg::Move((f64::NAN, 1.0)), Seg::Line((2.0, 2.0))], false, 8.0), None, "not a number");
        assert_eq!(placed(&[Seg::Move((1.0, 1.0)), Seg::Line((1e300, 2.0))], false, 8.0), None, "past what a path can hold");
    }

    /// A route with a curve is a path of absolute commands from the corner of the box of its control points.
    #[test]
    fn a_curve_makes_a_path() {
        let route = [Seg::Move((1.0, 1.0)), Seg::Curve((1.5, 2.0), (2.5, 0.0), (3.0, 1.0)), Seg::Line((4.0, 1.0))];
        let placed = placed(&route, false, 4.0).unwrap();
        assert!(placed.path);
        // The page is 4 inches high: the control points reach from y 0 to y 2 up the page, which is 4 to 2 inches down from its top.
        assert_eq!(placed.view_box, "0 0 7620 5080", "x from 1 to 4 inches, y from 0 to 2 inches");
        assert_eq!(placed.data, "M 0 2540 C 1270 0 3810 5080 5080 2540 L 7620 2540", "{placed:?}");
    }

    /// A row of `kind` with the cells `cells` (each a number).
    fn row_with(kind: &str, ix: u32, cells: &[(&str, f64)]) -> Row {
        let mut r = Row { row_type: Some(Arc::from(kind)), ix: Some(ix), ..Row::default() };
        for (name, v) in cells {
            r.cells.insert(CellName::new(name), Cell::constant(Value::from_number(*v).unwrap()));
        }
        r
    }

    /// A point of a cubic at `t`.
    fn cubic_at(p0: (f64, f64), c1: (f64, f64), c2: (f64, f64), p1: (f64, f64), t: f64) -> (f64, f64) {
        let u = 1.0 - t;
        let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
        (a * p0.0 + b * c1.0 + c * c2.0 + d * p1.0, a * p0.1 + b * c1.1 + c * c2.1 + d * p1.1)
    }

    /// Every point of every curve of `segs` (at nine places each) lies within `tolerance` of the circle about `centre` of radius `radius`, and the box of the control points is the box of
    /// those points within `tolerance`: no control point stands outside the curve's own extent.
    fn assert_on_circle(segs: &[Seg], centre: (f64, f64), radius: f64, tolerance: f64) {
        let mut at = match segs.first() {
            Some(Seg::Move(p)) => *p,
            other => panic!("a move first: {other:?}"),
        };
        let (mut drawn, mut controls) = ([f64::MAX, f64::MAX, f64::MIN, f64::MIN], [f64::MAX, f64::MAX, f64::MIN, f64::MIN]);
        let grow = |b: &mut [f64; 4], p: (f64, f64)| *b = [b[0].min(p.0), b[1].min(p.1), b[2].max(p.0), b[3].max(p.1)];
        grow(&mut drawn, at);
        grow(&mut controls, at);
        for seg in segs.iter().skip(1) {
            let Seg::Curve(c1, c2, p) = *seg else { panic!("curves only: {seg:?}") };
            for k in 1..=9 {
                let q = cubic_at(at, c1, c2, p, f64::from(k) / 10.0);
                let off = ((q.0 - centre.0).hypot(q.1 - centre.1) - radius).abs();
                assert!(off < tolerance, "{q:?} is {off} off the circle");
                grow(&mut drawn, q);
            }
            for q in [c1, c2, p] {
                grow(&mut controls, q);
            }
            grow(&mut drawn, p);
            at = p;
        }
        for (a, b) in drawn.iter().zip(controls.iter()) {
            assert!((a - b).abs() < tolerance, "the box of the control points {controls:?} is the curve's own {drawn:?}");
        }
    }

    /// **An arc of an `EllipticalArcTo` is the curves of the renderer's arc**: a half circle of radius 0.75 over the segment's length, from its begin through its top to its
    /// end, is cubics of at most an eighth of a turn that leave the begin and reach the end exactly, lie on the circle, and are cut at its top, where it turns on the page, so that the box of
    /// their control points is the half circle's own box.
    #[test]
    fn an_elliptical_arc_is_the_curves_of_the_arc_cut_where_it_turns_on_the_page() {
        let rows = vec![
            row("MoveTo", 1, 0.0, 0.0),
            row_with("EllipticalArcTo", 2, &[("X", 1.5), ("Y", 0.0), ("A", 0.75), ("B", 0.75), ("C", 0.0), ("D", 1.0)]),
        ];
        let sheet = segment(rows, &OPEN);
        let outline = outline_of(&sheet, &Affine::IDENTITY, &mut 0).unwrap();
        assert!(!outline.filled);
        assert_eq!(outline.segs.len(), 5, "a move and a half turn in four eighths: {:?}", outline.segs);
        assert_eq!(outline.segs.first(), Some(&Seg::Move((3.25, 3.0))));
        assert!(matches!(outline.segs.last(), Some(Seg::Curve(_, _, p)) if *p == (4.75, 3.0)), "the end exactly");
        assert!(
            matches!(outline.segs.get(2), Some(Seg::Curve(_, _, p)) if (p.0 - 4.0).abs() < 1e-12 && (p.1 - 3.75).abs() < 1e-12),
            "cut at the top"
        );
        assert_on_circle(&outline.segs, (4.0, 3.0), 0.75, 1e-5);
        // Turned an eighth of a turn about its pin, the arc turns on the page at other places: it is still cut where it does, and the box of the control points is the arc's.
        let mut turned = sheet.clone();
        number(&mut turned, "Angle", std::f64::consts::FRAC_PI_4);
        let outline = outline_of(&turned, &Affine::IDENTITY, &mut 0).unwrap();
        assert_on_circle(&outline.segs, (4.0, 3.0), 0.75, 1e-5);
    }

    /// **A lone `Ellipse` that fills is a closed area**: a move to its first point, a full turn of curves back to it exactly, and the path closed with `Z`.
    #[test]
    fn a_lone_ellipse_that_fills_is_a_closed_path() {
        let ellipse = row_with("Ellipse", 1, &[("X", 0.0), ("Y", 0.0), ("A", 0.5), ("B", 0.0), ("C", 0.0), ("D", 0.5)]);
        let sheet = segment(vec![ellipse], &[("NoFill", 0.0)]);
        let outline = outline_of(&sheet, &Affine::IDENTITY, &mut 0).unwrap();
        assert!(outline.filled);
        assert_eq!(outline.segs.len(), 9, "a move and eight eighths of a turn");
        let (Some(Seg::Move(first)), Some(Seg::Curve(_, _, last))) = (outline.segs.first(), outline.segs.last()) else {
            panic!("{:?}", outline.segs)
        };
        assert_eq!(first, last, "back to the first point, to the last digit");
        // The ellipse is about the frame's origin, which the pin puts at (3.25, 3) on the page.
        assert_on_circle(&outline.segs, (3.25, 3.0), 0.5, 1e-5);
        let placed = placed(&outline.segs, outline.filled, 8.5).unwrap();
        assert!(placed.path && placed.data.starts_with("M ") && placed.data.ends_with(" Z"), "{}", placed.data);
        assert_eq!((placed.width, placed.height), (2540, 2540), "the circle's box, a diameter of an inch");
    }

    /// **A lone `Ellipse` that does not fill is a closed path too** (CodeRabbit s3-05 #16): a full turn has no ends, so the path closes with `Z` and no caps show at the seam.
    #[test]
    fn a_lone_ellipse_that_does_not_fill_is_closed_all_the_same() {
        let ellipse = row_with("Ellipse", 1, &[("X", 0.0), ("Y", 0.0), ("A", 0.5), ("B", 0.0), ("C", 0.0), ("D", 0.5)]);
        let sheet = segment(vec![ellipse], &[("NoFill", 1.0)]);
        let outline = outline_of(&sheet, &Affine::IDENTITY, &mut 0).unwrap();
        let placed = placed(&outline.segs, outline.filled, 8.5).unwrap();
        assert!(placed.path && placed.data.starts_with("M ") && placed.data.ends_with(" Z"), "{}", placed.data);
    }

    /// **A closed polygon that fills is a path closed with `Z`**, its last point its first; one that fills and is open has no form (DiaCraft fills it as if closed and strokes it open); one that
    /// does not fill is the polyline it was, open.
    #[test]
    fn a_closed_area_that_fills_is_a_closed_path_and_an_open_one_has_no_form() {
        let closed = || vec![row("MoveTo", 1, 0.0, 0.0), row("LineTo", 2, 1.5, 0.0), row("LineTo", 3, 0.75, 0.5), row("LineTo", 4, 0.0, 0.0)];
        let outline = outline_of(&segment(closed(), &[("NoFill", 0.0)]), &Affine::IDENTITY, &mut 0).unwrap();
        assert!(outline.filled);
        let written = placed(&outline.segs, outline.filled, 8.5).unwrap();
        assert!(written.path, "a path, which may be closed");
        assert_eq!(written.data, "M 0 1270 L 3810 1270 L 1905 0 L 0 1270 Z");
        // Within the tolerance of a closed path (1E-5 of an inch) the last point is put on the first.
        let mut near = closed();
        near[3] = row("LineTo", 4, 0.000_001, 0.0);
        let outline = outline_of(&segment(near, &[("NoFill", 0.0)]), &Affine::IDENTITY, &mut 0).unwrap();
        assert_eq!(outline.segs.first().map(|s| ends_of(std::slice::from_ref(s))), outline.segs.last().map(|s| ends_of(std::slice::from_ref(s))));
        let mut open = closed();
        open[3] = row("LineTo", 4, 0.1, 0.0);
        assert_eq!(outline_of(&segment(open, &[("NoFill", 0.0)]), &Affine::IDENTITY, &mut 0), None, "filled and open");
        let outline = outline_of(&segment(closed(), &OPEN), &Affine::IDENTITY, &mut 0).unwrap();
        assert!(!outline.filled);
        assert!(!placed(&outline.segs, outline.filled, 8.5).unwrap().path, "an outline that does not fill is the polyline it was");
    }

    /// The arcs DiaCraft draws as their chord are written as that chord: an `ArcTo` of no bow, and an `EllipticalArcTo` whose three points are on one line; one of ratio 0 on a frame of no
    /// height is the way to its middle point and on to its end.
    #[test]
    fn an_arc_drawn_as_its_chord_is_written_as_the_chord() {
        let flat = vec![row("MoveTo", 1, 0.0, 0.0), row_with("ArcTo", 2, &[("X", 1.5), ("Y", 0.0), ("A", 0.0)]), row("LineTo", 3, 1.5, 0.2)];
        let outline = outline_of(&segment(flat, &OPEN), &Affine::IDENTITY, &mut 0).unwrap();
        assert_eq!(outline.segs.get(1), Some(&Seg::Line((4.75, 3.0))));
        let on_a_line = vec![
            row("MoveTo", 1, 0.0, 0.0),
            row_with("EllipticalArcTo", 2, &[("X", 1.5), ("Y", 0.0), ("A", 0.75), ("B", 0.0), ("C", 0.0), ("D", 1.0)]),
            row("LineTo", 3, 1.5, 0.2),
        ];
        let outline = outline_of(&segment(on_a_line, &OPEN), &Affine::IDENTITY, &mut 0).unwrap();
        assert_eq!(outline.segs.get(1), Some(&Seg::Line((4.75, 3.0))));
        let ratio_0 = vec![
            row("MoveTo", 1, 0.0, 0.0),
            row_with("EllipticalArcTo", 2, &[("X", 1.5), ("Y", 0.0), ("A", 0.75), ("B", 0.3), ("C", 0.0), ("D", 0.0)]),
        ];
        let outline = outline_of(&segment(ratio_0, &OPEN), &Affine::IDENTITY, &mut 0).unwrap();
        assert_eq!(outline.segs.get(1..), Some(&[Seg::Line((4.0, 3.3)), Seg::Line((4.75, 3.0))][..]));
        // An arc whose arithmetic overflows has no form: the renderer draws its chord and warns.
        let huge = vec![row("MoveTo", 1, 0.0, 0.0), row_with("ArcTo", 2, &[("X", 1.5), ("Y", 0.0), ("A", 1e200)])];
        assert_eq!(outline_of(&segment(huge, &OPEN), &Affine::IDENTITY, &mut 0), None);
    }
}
