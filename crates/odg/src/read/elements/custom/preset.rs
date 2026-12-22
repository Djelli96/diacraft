mod build;
mod builder;
mod catalog;
mod extra;
mod shapes;

use build::build;
use builder::{Corner, Dir, Pb, corner_rect, fill, fill_eo, fill_only, mid_sites, orient, shade, simple, stroke_only, vis};
use catalog::Handle;

/// The largest an adjust value may be: ECMA-376's own values stay under a million.
pub(crate) const MOST_ADJUST: f64 = 1.0e8;

/// The size of the box a preset is built in, on its longer side.
const DESIGN: f64 = 1_000.0;

/// The geometry of the preset `name` for a frame of `w` by `h` (any unit) with adjust values `adjust`, in a box whose longer side is
/// [`DESIGN`], and the box's size: a coordinate of the geometry over that size is the share of the frame. `None` for a name the gallery does
/// not hold, or a frame with no area.
pub(crate) fn geometry_of(name: &str, w: f64, h: f64, adjust: &[f64]) -> Option<(Geometry, f64, f64)> {
    if !(w.is_finite() && h.is_finite()) || w <= 0.0 || h <= 0.0 {
        return None;
    }
    let scale = DESIGN / w.max(h);
    let (dw, dh) = (w * scale, h * scale);
    let held: Vec<f64> = adjust.iter().take(32).map(|v| if v.is_finite() { v.clamp(-MOST_ADJUST, MOST_ADJUST) } else { 0.0 }).collect();
    build(name, dw, dh, &held).map(|g| (g, dw, dh))
}
