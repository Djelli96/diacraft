//! * **Where.** The picture's frame (device pixels, y down, origin at its top-left corner) is stretched onto the picture box, top edge to
//!   top edge, each axis on its own. The caller has pushed the cut to the frame or to `ClippingPath`; the
//!   picture adds the clips of its own items.
//! * **Items** are filled and stroked paths (solid colours and the gradients of EMF+), bitmaps (decoded once, when the picture is kept)
//!   and text. Text goes through the font database: the family is found ignoring case, the letters are placed where the file says (by the
//!   advances it gives, or by the face's own when it gives none), and sized from the em or the cell. It is written as outlines.
//! * **The report.** What the crate left out (`Picture::report`) and what is left out here (a symbol font that cannot be found, a bitmap
//!   that does not decode, the frame's time running out) become one row for the picture, naming the first detail of the list.
//! * **Cost.** The items are walked with the frame's time budget checked between small groups of them; a bitmap that is drawn by many
//!   items is decoded once; a clip is pushed once for the run of items that share it.
use std::time::Duration;

use diacraft_color::Rgba;
use diacraft_fonts::{Cover, Face, FontStyle};
use crate::frame::{Frame, ShapeCtx};
use crate::limits::{
    MAX_DASHES, MAX_GRADIENT_STOPS, MAX_METAFILE_ITEMS_PER_FRAME, MAX_PICTURE_PIXELS, MAX_STROKE_PX, MIN_DASH_PERIOD_PX, WORK_PER_DASH,
    WORK_PER_GLYPH, WORK_PER_META_ITEM,
};
use crate::picture::{Decoded, Format, check_size, decode_bmp, decode_jpeg, decode_png, header_size, pixmap_of, sniff, to_pixmap};
use crate::skips::SkipKind;
use crate::target::{Gradient, GradientKind, GradientStop, Paint, Refused, Target};
    image: mf::Image,
    size: (u32, u32),
}
    pub clock: crate::clock::Clock,
    #[cfg(test)]
    pub(crate) fn unlimited() -> DecodeRoom {
        DecodeRoom { left: None, force: true, clock: crate::clock::Clock::system(), pixels: u64::MAX, short: false }
    }

    /// No time at all, and the forced decode unused.
    #[cfg(test)]
    pub(crate) fn spent() -> DecodeRoom {
        DecodeRoom { left: Some(Duration::ZERO), force: true, clock: crate::clock::Clock::system(), pixels: u64::MAX, short: false }
    }
}
    pic: mf::Picture,
    /// The bitmaps by the address of the (emptied) data an item holds: items that draw one image share one entry.
    bitmaps: HashMap<usize, Result<Bitmap, NotDrawn>>,
        if self.frames >= MAX_DECODING_FRAMES {
    /// How many bitmaps are decoded, and how many wait.
    #[cfg(test)]
    #[cfg(test)]
    fn decoded(&self) -> usize {
        self.bitmaps.values().filter(|b| b.is_ok()).count()
    }

    #[cfg(test)]
    fn waiting(&self) -> usize {
        self.pending.len()
    }

impl<T: Target> Frame<'_, '_, '_, T> {
    /// Draws a metafile into the box of a picture shape (the caller has cut to the frame or the clipping path: `clip`).
            return;
            return;
            return;
            return;
            return;
            return;
        let slant = if resolved.synthetic_italic { SLANT } else { 0.0 };
            glyphs.push(if c.is_control() || out_of_time { None } else { self.meta_glyph(&face, *c, t.font.symbol, &mut found) });
        }
        let mut origins: Vec<[f64; 2]> = match &t.placement {
        };
        let band = |lo: f64, hi: f64| -> BezPath {
            let at = |p: [f64; 2], k: f64| to_paper * Point::new(p[0] + up[0] * k, p[1] + up[1] * k);
            let mut path = BezPath::new();
            path.move_to(at(first, lo));
            path.line_to(at(end, lo));
            path.line_to(at(end, hi));
            path.line_to(at(first, hi));
            path.close_path();
            path
        };
        if let Some(bg) = t.background {
            self.meta_fill(&band(-descent, ascent), rgba(bg), drawing);
        }
        let mut combined = BezPath::new();
        for ((g, o), _) in glyphs.iter().zip(origins.iter()).zip(chars.iter()) {
            let place = to_paper * Affine::new([right[0] / gu, right[1] / gu, up[0] / gu, up[1] / gu, o[0], o[1]]);
            let embolden = resolved.synthetic_bold;
            self.meta_fill(&combined, color, drawing);
            if embolden {
                let width = em * to_paper.determinant().abs().sqrt() * EMBOLDEN;
                self.meta_outline(&combined, width, color, drawing);
            }
        }
        // Underline and strike-out are bands the face recommends, or a plain one.
        if t.font.underline {
            let u = face.underline().unwrap_or(diacraft_fonts::Stroke { top: -0.1, thickness: 0.05 });
            self.meta_fill(&band(u.top - u.thickness, u.top), color, drawing);
        }
        if t.font.strike_out {
            let s = face.strikeout().unwrap_or(diacraft_fonts::Stroke { top: 0.3, thickness: 0.05 });
            self.meta_fill(&band(s.top - s.thickness, s.top), color, drawing);
        }
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    fn picture_of(n: usize, side: u32) -> mf::Picture {
}
