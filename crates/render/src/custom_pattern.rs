//! A fill or a line drawn with a master as its pattern.
//!
//! A `FillPattern` or a `LinePattern` of 254 whose formula is `USE("<name>")` names a master (found as a custom line end's is, by `NameU` or `UniqueID`, through inheritance: the lookup of
//! `custom_end.rs`). Its `PatternFlags` say, **by their bits** (not MS-VSDX's short table), what it is and how it covers:
//!
//! | Bits | Meaning |
//! |---|---|
//! | 4 | a fill pattern; then no bit repeats the tile, `&H1000` draws one copy at the centre, `&H2000` stretches one copy to the fill (both: centred); `&H4000` scales it with the page |
//! | 1 | a line pattern; then the mode in 16 and 32: 0 tiled and deformed along a curve, 16 tiled, 32 stretched to a whole count, 48 annotated; 64 scales it with the page |
//!
//! **The tile** (the project rule): the master's page, `PageWidth` by `PageHeight` of its own drawing units, with every shape of the master on it as the master places
//! them, a group's members inside it. A tile is as big on paper as the master's page is (its own drawing scale) unless the pattern scales with the page: then a unit of the master is a unit of
//! the drawing, and the page's scale sizes it (`&H4000`, 64).
//!
//! **A fill pattern**: the tile's shapes are drawn **with their own formats**: a section that fills paints its shape's foreground (a gradient its first stop, a
//! hatch its marks: a tile is plain colours), and one that outlines is stroked in its shape's line colour at its weight, solid. Nothing is painted between them: the shape's own foreground and
//! ground are not. The copies are clipped to the fill, and the fill's transparency (`FillForegndTrans`) is laid over each colour of the tile. **The repeat begins at the shape's own origin**
//! (the lower-left corner of its box in its own frame), so the tiles move, turn and flip with the shape and line up between shapes of the same frame; one centred copy sits
//! on the middle of the fill's box, and a stretched one fills that box.
//!
//! **A line pattern** (is `unknown`; DiaCraft's design): copies of the tile are laid along the line from its start, each the master's length along it and its height
//! across it, the page's middle on the line, **each turned to the way the line runs** where it lies (the chord of its stretch of the line), and stretched along it to meet the next. Mode 16
//! (tiled) and mode 0 (tiled and deformed) are both drawn so; the last copy is cut where the line ends. Mode 32 (stretched) lays a whole count, the number of masters' lengths the line holds
//! rounded, at least one, each stretched to the same share. Mode 48 (annotated) is a solid line, with the note, until a source says what it draws. The tile's shapes are drawn **in the line's
//! colour and transparency**, its outlines as wide as the line is heavy, as a custom line end's are (a sample stroke's own weight is 0: it takes the line's). Each subpath begins its copies again.
//!
//! **What is not drawn**: a `USE` that finds no master, a master whose bits are not that kind of pattern, a master past the caps of `limits.rs` (counted before it is
//! built, by the count a line end shares), a tile with no size, and a fill or a line past the count of copies: the fill paints its foreground and the line is solid, and the frame says so
//! ([`crate::SkipKind::CustomPattern`]). A `USE` inside a pattern master is not followed: its shape paints its own foreground.

use std::sync::Arc;

use diacraft_color::Rgba;
use diacraft_doc::{Document, Master, Owner, ShapeRef, SheetRef};
use diacraft_geom::{combined_fill, kurbo::Size};
use kurbo::{Affine, BezPath, PathEl, Point, Rect, Vec2};

use crate::corners;
use crate::custom_end::{self, Caps, Count, Refusal};
use crate::frame::local_transform;
use crate::geometry;
use crate::limits::{MAX_PATTERN_COPIES, MAX_PATTERN_DEPTH, MAX_PATTERN_PIECES, MAX_PATTERN_ROWS, MAX_PATTERN_SECTIONS, MAX_PATTERN_SHAPES};
use crate::read::{Cx, sheet_of};
use crate::skips::SkipKind;
use crate::style::{FillLook, Looks};

/// The bit of `PatternFlags` that makes a master a line pattern.
const IS_LINE: u32 = 1;
/// The bit that makes it a fill pattern.
const IS_FILL: u32 = 4;
/// A fill's bits: one centred copy, one stretched copy, scaled with the page.
const FILL_CENTRE: u32 = 0x1000;
const FILL_STRETCH: u32 = 0x2000;
const FILL_SCALED: u32 = 0x4000;
/// A line's bits: the mode (0, 16, 32, 48) and scaled with the page.
const LINE_MODE: u32 = 0x30;
const LINE_STRETCHED: u32 = 32;
const LINE_ANNOTATED: u32 = 48;
const LINE_SCALED: u32 = 64;

/// The caps a pattern master is counted against before it is built.
const PATTERN_CAPS: Caps =
    Caps { sections: MAX_PATTERN_SECTIONS, rows: MAX_PATTERN_ROWS, shapes: MAX_PATTERN_SHAPES, depth: MAX_PATTERN_DEPTH, one_top: false };

/// The most points a line's path is flattened to for laying copies along it: past it the line is solid.
const MAX_LINE_POINTS: usize = 100_000;

/// How far a coordinate of a copy may be from the origin, in paper inches: past it a copy is one no target draws.
const MOST_REACH: f64 = 1.0e7;

/// How a fill pattern covers its fill.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tiling {
    Repeat,
    Centre,
    Stretch,
}

/// How a line pattern covers its line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Along {
    /// Modes 0 and 16: copies of the master's length, the last cut at the end.
    Tiled,
    /// Mode 32: a whole count, each stretched to the same share.
    Stretched,
    /// Mode 48: drawn solid with the note.
    Annotated,
}

/// The fill pattern a master's flags say: how it covers and whether it scales with the page; `None` for a master that is no fill pattern.
pub(crate) fn fill_mode(flags: u32) -> Option<(Tiling, bool)> {
    if flags & IS_FILL == 0 {
        return None;
    }
    let tiling = if flags & FILL_CENTRE != 0 {
        Tiling::Centre
    } else if flags & FILL_STRETCH != 0 {
        Tiling::Stretch
    } else {
        Tiling::Repeat
    };
    Some((tiling, flags & FILL_SCALED != 0))
}

/// The line pattern a master's flags say; `None` for a master that is no line pattern.
pub(crate) fn line_mode(flags: u32) -> Option<(Along, bool)> {
    if flags & IS_LINE == 0 {
        return None;
    }
    let along = match flags & LINE_MODE {
        LINE_STRETCHED => Along::Stretched,
        LINE_ANNOTATED => Along::Annotated,
        _ => Along::Tiled,
    };
    Some((along, flags & LINE_SCALED != 0))
}

/// Why a pattern is not drawn: every reason but [`Why::Budget`] paints the plain fill or line, with the note.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Why {
    /// The cell names no master, or none of the document has that name.
    NotFound,
    /// The master's flags are not that kind of pattern.
    NotThatKind,
    /// The annotate mode of a line pattern, which no source describes.
    Annotated,
    /// The master is past the caps, or has nothing to draw.
    Master(Refusal),
    /// The tile has no size, or a copy would be no number a target takes.
    Unusable,
    /// More copies than a shape or a frame draws.
    TooMany,
    /// The frame's work budget has no room: nothing is drawn.
    Budget,
}

impl Why {
    /// The words of the note.
    pub(crate) fn words(self) -> &'static str {
        match self {
            Why::NotFound => "no master of that name",
            Why::NotThatKind => "the master's PatternFlags are not that kind of pattern",
            Why::Annotated => "an annotated line pattern, drawn solid",
            Why::Master(Refusal::PastCaps) => "the master is past the caps of a pattern",
            Why::Master(_) => "the master has nothing to draw",
            Why::Unusable => "the master's page has no size the drawing can use",
            Why::TooMany => "too many copies of the tile",
            Why::Budget => "the frame's work budget",
        }
    }
}

/// One shape of a tile: its fill and its outline in the tile's frame (the master's page, its drawing units), each with the colour its own cells give, and its line's weight and cap.
#[derive(Clone, Debug)]
pub(crate) struct Part {
    pub fill: BezPath,
    pub fill_colour: Option<Rgba>,
    pub stroke: BezPath,
    pub stroke_colour: Option<Rgba>,
    /// Paper inches.
    pub weight: f64,
    pub cap: u8,
}

/// A pattern master built: its page, how big a unit of it is on paper, and its shapes.
#[derive(Clone, Debug)]
pub(crate) struct Tile {
    /// The master's page in its own drawing units.
    pub width: f64,
    pub height: f64,
    /// Paper inches to a drawing unit of the master (its page's `PageScale` over `DrawingScale`).
    pub own_scale: f64,
    pub parts: Vec<Part>,
    /// The box of every part, in the tile's frame.
    pub reach: Rect,
    /// The rows of geometry built.
    pub rows: usize,
}

/// The master a cell's `USE` names (`custom_end::master_named`).
pub(crate) fn find<'d>(doc: &'d Document, used: Option<&Arc<str>>) -> Result<&'d Master, Why> {
    used.and_then(|name| custom_end::master_named(doc, name)).ok_or(Why::NotFound)
}

/// Counts `master` against the caps of a pattern before anything is built (`custom_end::count`).
pub(crate) fn count(cx: &Cx<'_, '_>, master: &Master) -> Result<Count, Why> {
    custom_end::count(cx, master, &PATTERN_CAPS).map_err(Why::Master)
}

/// A finite number, or 0.
fn finite(n: f64) -> f64 {
    if n.is_finite() { n } else { 0.0 }
}

/// A cell of the master's page that holds a positive number, or `None`.
fn positive(cx: &Cx<'_, '_>, master: u32, name: &str) -> Option<f64> {
    let n = cx.num(&SheetRef::Master(master), name);
    (n.is_finite() && n > 0.0).then_some(n)
}

/// The paint of a tile's fill from its shape's look: the foreground, or a gradient's first stop, or a hatch's marks; a `USE` here is not followed (its foreground).
fn plain_colour(look: &FillLook) -> Option<Rgba> {
    match look {
        FillLook::None => None,
        FillLook::Solid(c) => Some(*c),
        FillLook::Gradient(spec) => spec.stops.first().map(|s| s.color),
        FillLook::Pattern { fore, .. } | FillLook::Custom { fore, .. } => Some(*fore),
    }
}

/// Builds the shapes of `master`, counted by [`count`], in the frame of its page. `rows_left` is what the frame may still build.
pub(crate) fn build(cx: &Cx<'_, '_>, master: &Master, rows_left: usize) -> Result<Tile, Why> {
    let owner = Owner::Master(master.id);
    let who = || "a pattern's master".to_owned();
    let tops = cx.res.shapes(owner).map_or(0, |tops| tops.len());
    let mut stack: Vec<(ShapeRef, Affine, usize)> =
        (0..tops).rev().filter_map(|i| u32::try_from(i).ok()).map(|i| (ShapeRef::top(owner, i), Affine::IDENTITY, 0usize)).collect();
    let (mut parts, mut rows) = (Vec::new(), 0usize);
    while let Some((at, parent, depth)) = stack.pop() {
        let Some(shape) = cx.res.shape(&at) else { continue };
        if shape.del || depth >= MAX_PATTERN_DEPTH {
            continue;
        }
        let sheet = sheet_of(&at);
        let affine = parent * local_transform(cx, &sheet);
        let size = Size::new(finite(cx.num(&sheet, "Width")), finite(cx.num(&sheet, "Height")));
        let Some(geom) = geometry::build(cx, &sheet, size, rows_left.saturating_sub(rows), &who) else { return Err(Why::Master(Refusal::PastCaps)) };
        rows = rows.saturating_add(geom.rows);
        let fill = Looks::fill(cx, &sheet, None, &who);
        if matches!(fill, FillLook::Custom { .. }) {
            cx.note(SkipKind::CustomPattern, || "a pattern inside a pattern's master is not followed: its foreground is painted".to_owned());
        }
        let line = Looks::line(cx, &sheet, None, &who);
        let rounding = cx.num(&sheet, "Rounding").max(0.0);
        let rounded = |p: &BezPath| if rounding > 0.0 { corners::round(p, rounding) } else { p.clone() };
        let no_fill = matches!(fill, FillLook::None);
        let filled = rounded(&combined_fill(geom.sections.iter().filter(|s| s.flags.paint(no_fill).fill).map(|s| (&s.fill, s.flags))));
        let mut outline = BezPath::new();
        if line.is_some() {
            for section in geom.sections.iter().filter(|s| s.flags.paint(false).stroke) {
                outline.extend(rounded(&section.stroke).elements().iter().copied());
            }
        }
        let part = Part {
            fill: affine * filled,
            fill_colour: plain_colour(&fill),
            stroke: affine * outline,
            stroke_colour: line.as_ref().map(|l| l.color),
            weight: line.as_ref().map_or(0.0, |l| finite(l.weight).max(0.0)),
            cap: line.as_ref().map_or(0, |l| l.cap),
        };
        if !(part.fill.is_empty() && part.stroke.is_empty()) {
            parts.push(part);
        }
        for i in (0..shape.children.len()).rev() {
            if let Ok(i) = u32::try_from(i) {
                stack.push((at.child(i), affine, depth + 1));
            }
        }
    }
    let reach = parts.iter().flat_map(|p| [&p.fill, &p.stroke]).filter(|p| !p.is_empty()).map(|p| p.control_box()).reduce(|a, b| a.union(b));
    let Some(reach) = reach else { return Err(Why::Master(Refusal::NoGeometry)) };
    if ![reach.x0, reach.y0, reach.x1, reach.y1].iter().all(|c| c.is_finite() && c.abs() <= MOST_REACH) {
        return Err(Why::Unusable);
    }
    // A page with no size tiles by the box of what it draws.
    let width = positive(cx, master.id, "PageWidth").unwrap_or_else(|| reach.width());
    let height = positive(cx, master.id, "PageHeight").unwrap_or_else(|| reach.height());
    let own_scale = positive(cx, master.id, "PageScale").unwrap_or(1.0) / positive(cx, master.id, "DrawingScale").unwrap_or(1.0);
    if !(width.is_finite() && height.is_finite() && own_scale.is_finite() && own_scale > 0.0) {
        return Err(Why::Unusable);
    }
    Ok(Tile { width, height, own_scale, parts, reach, rows })
}

impl Tile {
    /// The rows of geometry each copy draws: what the caps of copies count.
    pub(crate) fn rows_each(&self) -> usize {
        self.rows.max(1)
    }

    /// Paper inches to a unit of the tile: the master's own scale, or the page's for a pattern that scales with it.
    fn unit(&self, scaled: bool, page_scale: f64) -> f64 {
        if scaled { page_scale } else { self.own_scale }
    }

    /// The copies of the tile that cover `fill_box` (the fill's box in the shape's own frame, drawing units), each as the transform of the tile's frame to the shape's: repeated from the shape's
    /// origin, one centred, or one stretched. Only the copies that reach `view` (the part of the shape's frame the target shows) are made, at most [`MAX_PATTERN_COPIES`] and
    /// [`MAX_PATTERN_PIECES`] rows.
    pub(crate) fn fill_copies(
        &self,
        (tiling, scaled): (Tiling, bool),
        page_scale: f64,
        fill_box: Rect,
        view: Option<Rect>,
    ) -> Result<Vec<Affine>, Why> {
        let f = self.unit(scaled, page_scale) / page_scale;
        let (tw, th) = (self.width * f, self.height * f);
        if !(f.is_finite() && f > 0.0 && tw.is_finite() && th.is_finite() && tw > 0.0 && th > 0.0) {
            return Err(Why::Unusable);
        }
        match tiling {
            Tiling::Centre => {
                let c = fill_box.center();
                Ok(vec![Affine::translate((c.x - tw / 2.0, c.y - th / 2.0)) * Affine::scale(f)])
            }
            Tiling::Stretch => {
                if fill_box.width() <= 0.0 || fill_box.height() <= 0.0 {
                    return Ok(Vec::new());
                }
                Ok(vec![
                    Affine::translate((fill_box.x0, fill_box.y0))
                        * Affine::scale_non_uniform(fill_box.width() / self.width, fill_box.height() / self.height),
                ])
            }
            Tiling::Repeat => {
                let region = view.map_or(fill_box, |v| fill_box.intersect(v));
                if region.width() <= 0.0 || region.height() <= 0.0 {
                    return Ok(Vec::new());
                }
                let reach = Rect::new(self.reach.x0 * f, self.reach.y0 * f, self.reach.x1 * f, self.reach.y1 * f);
                // A copy at column i covers i * tw + reach: the columns whose drawing reaches the region.
                let span = |lo: f64, hi: f64, near: f64, far: f64, step: f64| ((lo - far) / step).floor()..((hi - near) / step).ceil();
                let (cols, rws) = (span(region.x0, region.x1, reach.x0, reach.x1, tw), span(region.y0, region.y1, reach.y0, reach.y1, th));
                let (nx, ny) = (cols.end - cols.start, rws.end - rws.start);
                let copies = nx * ny;
                if !(copies.is_finite() && cols.start.abs() < 1.0e9 && rws.start.abs() < 1.0e9) {
                    return Err(Why::Unusable);
                }
                if copies > MAX_PATTERN_COPIES as f64 || copies * self.rows_each() as f64 > MAX_PATTERN_PIECES as f64 {
                    return Err(Why::TooMany);
                }
                let (i0, j0) = (cols.start as i64, rws.start as i64);
                let (nx, ny) = (nx.max(0.0) as i64, ny.max(0.0) as i64);
                let mut out = Vec::with_capacity(usize::try_from(nx * ny).unwrap_or(0));
                for j in j0..j0 + ny {
                    for i in i0..i0 + nx {
                        out.push(Affine::translate((i as f64 * tw, j as f64 * th)) * Affine::scale(f));
                    }
                }
                Ok(out)
            }
        }
    }

    /// The copies of the tile along `path` (paper inches), each the transform of the tile's frame to paper and, for a copy cut at the end of its subpath, the rectangle of the tile's frame it is
    /// clipped to. `tolerance` is how true the path is followed, in paper inches.
    pub(crate) fn line_copies(
        &self,
        (along, scaled): (Along, bool),
        page_scale: f64,
        path: &BezPath,
        tolerance: f64,
    ) -> Result<Vec<(Affine, Option<Rect>)>, Why> {
        if along == Along::Annotated {
            return Err(Why::Annotated);
        }
        let k = self.unit(scaled, page_scale);
        let length = self.width * k;
        if !(k.is_finite() && k > 0.0 && length.is_finite() && length > 0.0) {
            return Err(Why::Unusable);
        }
        let lines = polylines(path, tolerance)?;
        // Counted before any copy is made.
        let mut total = 0.0;
        for line in &lines {
            total += match along {
                Along::Stretched => (line.length() / length).round().max(1.0),
                _ => (line.length() / length).ceil(),
            };
        }
        if !total.is_finite() || total > MAX_PATTERN_COPIES as f64 || total * self.rows_each() as f64 > MAX_PATTERN_PIECES as f64 {
            return Err(Why::TooMany);
        }
        let half = self.height / 2.0;
        let mut out = Vec::new();
        for line in &lines {
            let len = line.length();
            if len <= 0.0 {
                continue;
            }
            let (count, step) = match along {
                Along::Stretched => {
                    let n = (len / length).round().max(1.0);
                    (n as usize, len / n)
                }
                _ => ((len / length).ceil() as usize, length),
            };
            for c in 0..count {
                let s0 = c as f64 * step;
                let s1 = (s0 + step).min(len);
                let (p0, p1) = (line.at(s0), line.at(s1));
                let chord = p1 - p0;
                let span = chord.hypot();
                if !(span.is_finite() && span > 1.0e-12) {
                    continue;
                }
                let u = chord / span;
                let n = Vec2::new(-u.y, u.x);
                // A whole copy is stretched to its chord; the last of a tiled line, shorter than the master, keeps its length and is cut where the line ends.
                let cut = s1 - s0 < step - 1.0e-9;
                let sx = if cut { k } else { span / self.width };
                let place = Affine::new([u.x * sx, u.y * sx, n.x * k, n.y * k, p0.x - n.x * k * half, p0.y - n.y * k * half]);
                let clip = cut.then(|| {
                    let margin = self.height + self.width + self.reach.width() + self.reach.height();
                    Rect::new(self.reach.x0 - margin, self.reach.y0 - margin, span / k, self.reach.y1 + margin)
                });
                out.push((place, clip));
            }
        }
        if out.is_empty() {
            // A closed subpath stretched to one copy starts and ends on the same point, so no copy is made: the caller strokes the line plainly.
            return Err(Why::Unusable);
        }
        Ok(out)
    }
}

/// A subpath flattened: its points and the length along it to each.
struct Polyline {
    points: Vec<Point>,
    at: Vec<f64>,
}

impl Polyline {
    fn length(&self) -> f64 {
        self.at.last().copied().unwrap_or(0.0)
    }

    /// The point `s` along the line.
    fn at(&self, s: f64) -> Point {
        let i = self.at.partition_point(|d| *d < s);
        if i == 0 {
            return self.points.first().copied().unwrap_or(Point::ZERO);
        }
        match (self.points.get(i - 1), self.points.get(i), self.at.get(i - 1), self.at.get(i)) {
            (Some(a), Some(b), Some(da), Some(db)) if db > da => a.lerp(*b, ((s - da) / (db - da)).clamp(0.0, 1.0)),
            _ => self.points.last().copied().unwrap_or(Point::ZERO),
        }
    }
}

/// The subpaths of `path` as polylines true to `tolerance`, a closed one back to its start; at most [`MAX_LINE_POINTS`] points in all.
fn polylines(path: &BezPath, tolerance: f64) -> Result<Vec<Polyline>, Why> {
    let mut out: Vec<Polyline> = Vec::new();
    let mut points = 0usize;
    let mut over = false;
    kurbo::flatten(path.iter(), tolerance, |el| {
        if over {
            return;
        }
        points += 1;
        if points > MAX_LINE_POINTS {
            over = true;
            return;
        }
        match el {
            PathEl::MoveTo(p) => out.push(Polyline { points: vec![p], at: vec![0.0] }),
            PathEl::LineTo(p) => {
                if let Some(line) = out.last_mut() {
                    let last = line.points.last().copied().unwrap_or(p);
                    let d = line.at.last().copied().unwrap_or(0.0) + last.distance(p);
                    line.points.push(p);
                    line.at.push(d);
                }
            }
            PathEl::ClosePath => {
                if let Some(line) = out.last_mut()
                    && let (Some(first), Some(last)) = (line.points.first().copied(), line.points.last().copied())
                {
                    let d = line.at.last().copied().unwrap_or(0.0) + last.distance(first);
                    line.points.push(first);
                    line.at.push(d);
                }
            }
            // `flatten` gives lines only.
            PathEl::QuadTo(..) | PathEl::CurveTo(..) => {}
        }
    });
    if over {
        return Err(Why::TooMany);
    }
    if out.iter().any(|l| !l.length().is_finite()) {
        return Err(Why::Unusable);
    }
    Ok(out)
}

/// How a fill pattern's tile covers a fill, as a file that holds the tile as a picture says it (`style:repeat` of an OpenDocument drawing).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileRepeat {
    /// Repeated (no bit).
    Repeat,
    /// One copy at the centre (`&H1000`).
    Centre,
    /// One copy stretched (`&H2000`).
    Stretch,
}

/// A fill pattern master's tile drawn as a picture: what a file that cannot hold the master as a pattern shows in its place.
#[derive(Clone, Debug, PartialEq)]
pub struct TilePicture {
    /// The picture, a PNG.
    pub png: Vec<u8>,
    pub repeat: TileRepeat,
    /// The tile's size on paper, in inches, under the master's own scale.
    pub width: f64,
    pub height: f64,
}

/// The most pixels a tile's picture has on its long side.
pub const MAX_TILE_PICTURE_PX: u32 = 512;

/// The tile of the fill pattern master named `name` (its `NameU` or `UniqueID`), drawn as a picture of at most `most_px` pixels on its long side (and at most 300 to the inch), its shapes in their
/// own colours on a clear ground, as a copy of the pattern is drawn on a page. `None` for a name no master has, a master that is no fill pattern, one past the caps or with
/// nothing to draw, and a tile with no size.
pub fn fill_tile_picture(doc: &Document, name: &str, most_px: u32) -> Option<TilePicture> {
    use crate::target::{Paint, Target};
    let mut ctx = crate::read::eval_ctx();
    let cx = Cx::new(doc, &mut ctx);
    let master = custom_end::master_named(doc, name)?;
    let (tiling, _) = fill_mode(master.pattern_flags.unwrap_or(0))?;
    count(&cx, master).ok()?;
    let tile = build(&cx, master, MAX_PATTERN_ROWS).ok()?;
    let (width, height) = (tile.width * tile.own_scale, tile.height * tile.own_scale);
    let most = f64::from(most_px.clamp(1, MAX_TILE_PICTURE_PX));
    let ppi = (most / width.max(height)).min(300.0);
    if !(ppi.is_finite() && ppi > 0.0 && width > 0.0 && height > 0.0) {
        return None;
    }
    let px = |v: f64| (v * ppi).ceil().clamp(1.0, most) as u16;
    let (pw, ph) = (px(width), px(height));
    let mut canvas = crate::canvas::Canvas::new(pw, ph, Affine::new([ppi, 0.0, 0.0, -ppi, 0.0, f64::from(ph)]));
    let place = Affine::scale(tile.own_scale);
    for part in &tile.parts {
        if let Some(colour) = part.fill_colour {
            let path = place * part.fill.clone();
            if !path.is_empty() && matches!(canvas.check(&path, 0.0), Ok(true)) {
                canvas.fill(&path, &Paint::Solid(colour), true);
            }
        }
        if let Some(colour) = part.stroke_colour {
            let path = place * part.stroke.clone();
            let width = crate::dash::Widths::of(part.weight, 1.0 / ppi).drawn;
            if !path.is_empty() && matches!(canvas.check(&path, width * ppi), Ok(true)) {
                let (cap, join) = crate::dash::cap_and_join(part.cap);
                let pen = kurbo::Stroke::new(width).with_caps(cap).with_join(join).with_miter_limit(crate::dash::MITRE_LIMIT);
                canvas.stroke(&path, &pen, &Paint::Solid(colour));
            }
        }
    }
    let pixels = crate::export::unpremultiply(&canvas.finish());
    let png = crate::export::encode_png(u32::from(pw), u32::from(ph), &pixels, Some(ppi)).ok()?;
    let repeat = match tiling {
        Tiling::Repeat => TileRepeat::Repeat,
        Tiling::Centre => TileRepeat::Centre,
        Tiling::Stretch => TileRepeat::Stretch,
    };
    Some(TilePicture { png, repeat, width, height })
}

#[cfg(test)]
mod tests;
