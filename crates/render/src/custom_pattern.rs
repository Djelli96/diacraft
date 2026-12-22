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
/// A fill's bits: one centred copy, one stretched copy, scaled with the page.
/// A finite number, or 0.
fn finite(n: f64) -> f64 {
    if n.is_finite() { n } else { 0.0 }
}

        let size = Size::new(finite(cx.num(&sheet, "Width")), finite(cx.num(&sheet, "Height")));
            weight: line.as_ref().map_or(0.0, |l| finite(l.weight).max(0.0)),
struct Polyline {
    points: Vec<Point>,
    at: Vec<f64>,
}

impl Polyline {
    fn length(&self) -> f64 {
    fn at(&self, s: f64) -> Point {
/// The most pixels a tile's picture has on its long side.
pub const MAX_TILE_PICTURE_PX: u32 = 512;

    use crate::target::{Paint, Target};
    let mut ctx = crate::read::eval_ctx();
    let mut canvas = crate::canvas::Canvas::new(pw, ph, Affine::new([ppi, 0.0, 0.0, -ppi, 0.0, f64::from(ph)]));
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
mod tests;
