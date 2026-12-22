//! A fill or a line drawn with a master as its pattern.
//!

use std::sync::Arc;

use diacraft_color::Rgba;
use diacraft_doc::{Document, Master, Owner, ShapeRef, SheetRef};

/// The bit of `PatternFlags` that makes a master a line pattern.
const IS_LINE: u32 = 1;
/// The bit that makes it a fill pattern.
const IS_FILL: u32 = 4;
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

/// The master a cell's `USE` names (`custom_end::master_named`).
pub(crate) fn find<'d>(doc: &'d Document, used: Option<&Arc<str>>) -> Result<&'d Master, Why> {
    used.and_then(|name| custom_end::master_named(doc, name)).ok_or(Why::NotFound)
}

/// Counts `master` against the caps of a pattern before anything is built (`custom_end::count`).
pub(crate) fn count(cx: &Cx<'_, '_>, master: &Master) -> Result<Count, Why> {
    custom_end::count(cx, master, &PATTERN_CAPS).map_err(Why::Master)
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

/// The tile of the fill pattern master named `name` (its `NameU` or `UniqueID`), drawn as a picture of at most `most_px` pixels on its long side (and at most 300 to the inch), its shapes in their
/// own colours on a clear ground, as a copy of the pattern is drawn on a page. `None` for a name no master has, a master that is no fill pattern, one past the caps or with
/// nothing to draw, and a tile with no size.
pub fn fill_tile_picture(doc: &Document, name: &str, most_px: u32) -> Option<TilePicture> {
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
    let repeat = match tiling {
        Tiling::Repeat => TileRepeat::Repeat,
        Tiling::Centre => TileRepeat::Centre,
        Tiling::Stretch => TileRepeat::Stretch,
    };
    Some(TilePicture { png, repeat, width, height })
}

#[cfg(test)]
