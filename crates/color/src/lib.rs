//! DiaCraft colour: sRGB colours, theme colour slots and DrawingML-style colour transforms
//! (tint, shade, luminance modulation/offset, alpha…), and the fixed palette of a colour index.
//!
//! The colour model is copied from DeckCraft's colour crate (`docs/provenance.md`). Cut: the colour-picker grid
//! (`theme_variants`, the standard colours), the preset and system colour name lists, which nothing here reads yet, and the dialog wording of
//! `SchemeSlot::label`, which had no user and no test. **The transforms are unverified:** they are the sibling's reading of how a theme's colours
//! change, and no spec of ours supports it, in progress, decides it, and the code is checked
//! against that spec when it lands. New: [`fixed_color`], the palette of the integers 0 to 23, and the names of two public colour lists, [`css_named`] (CSS) and [`x11_named`]
//! (X11, as Graphviz reads it), which the readers of other programs' files look colours up in.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

mod css_names;
#[cfg(kani)]
mod kani_proofs;
mod palette;
mod x11_names;

pub use css_names::lookup as css_named;
pub use palette::{FIXED_PALETTE, fixed_color};
pub use x11_names::lookup as x11_named;
    #[allow(clippy::self_named_constructors, reason = "the sibling apps' name for it; the colour crate's callers are copied from them")]
    pub fn to_f32(self) -> [f32; 4] {
        [self.r as f32 / 255.0, self.g as f32 / 255.0, self.b as f32 / 255.0, self.a as f32 / 255.0]
    }
    pub fn from_hsl(h: f64, s: f64, l: f64, a: u8) -> Self {
        let h = ((h % 360.0) + 360.0) % 360.0 / 360.0;
        let s = s.clamp(0.0, 1.0);
        let l = l.clamp(0.0, 1.0);
        if s == 0.0 {
            return Rgba::from_f64(l, l, l, a as f64 / 255.0);
        }
        let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
        let p = 2.0 * l - q;
        let f = |t: f64| {
            let t = if t < 0.0 {
                t + 1.0
            } else if t > 1.0 {
                t - 1.0
            } else {
                t
            };
            if t < 1.0 / 6.0 {
                p + (q - p) * 6.0 * t
            } else if t < 0.5 {
                q
            } else if t < 2.0 / 3.0 {
                p + (q - p) * (2.0 / 3.0 - t) * 6.0
            } else {
                p
            }
        };
        Rgba::from_f64(f(h + 1.0 / 3.0), f(h), f(h - 1.0 / 3.0), a as f64 / 255.0)
    }
    /// Linear interpolation (straight alpha).
/// three (the weights add up to 1), so a grey (`r == g == b`) is its own luma. [`ColorTransform::Gray`] works the same weights in floating
/// point and gives the same grey, but for the 3,464 colours whose luma is exactly a half, which it rounds down.
/// Apply transforms to a base colour.
pub fn apply(base: Rgba, transforms: &[ColorTransform]) -> Rgba {
    let mut c = base;
    for t in transforms {
        c = apply_one(c, *t);
    }
    c
}

fn pct(v: i32) -> f64 {
    v as f64 / 100_000.0
}

fn apply_one(c: Rgba, t: ColorTransform) -> Rgba {
    match t {
        // tint: towards white by (1 - value); shade: towards black by (1 - value), done in linear light. That is the sibling crate's
        // reading, and no spec of ours supports it: how a document's colour transforms act is unverified here, and a
        // specification in progress decides it. Until then this is a placeholder to check against that spec.
        ColorTransform::Tint(v) => {
            let k = pct(v).clamp(0.0, 1.0);
            map_linear(c, |x| x * k + (1.0 - k))
        }
        ColorTransform::Shade(v) => {
            let k = pct(v).clamp(0.0, 1.0);
            map_linear(c, |x| x * k)
        }
        ColorTransform::LumMod(v) => {
            let (h, s, l) = c.to_hsl();
            Rgba::from_hsl(h, s, l * pct(v), c.a)
        }
        ColorTransform::LumOff(v) => {
            let (h, s, l) = c.to_hsl();
            Rgba::from_hsl(h, s, l + pct(v), c.a)
        }
        ColorTransform::SatMod(v) => {
            let (h, s, l) = c.to_hsl();
            Rgba::from_hsl(h, s * pct(v), l, c.a)
        }
        ColorTransform::SatOff(v) => {
            let (h, s, l) = c.to_hsl();
            Rgba::from_hsl(h, s + pct(v), l, c.a)
        }
        ColorTransform::HueMod(v) => {
            let (h, s, l) = c.to_hsl();
            Rgba::from_hsl(h * pct(v), s, l, c.a)
        }
        ColorTransform::HueOff(v) => {
            let (h, s, l) = c.to_hsl();
            Rgba::from_hsl(h + v as f64 / 60_000.0, s, l, c.a)
        }
        ColorTransform::Alpha(v) => c.with_alpha((pct(v).clamp(0.0, 1.0) * 255.0).round() as u8),
        ColorTransform::AlphaMod(v) => c.with_alpha((c.a as f64 * pct(v)).round().clamp(0.0, 255.0) as u8),
        ColorTransform::AlphaOff(v) => c.with_alpha((c.a as f64 + pct(v) * 255.0).round().clamp(0.0, 255.0) as u8),
        ColorTransform::Comp => {
            let (h, s, l) = c.to_hsl();
            Rgba::from_hsl(h + 180.0, s, l, c.a)
        }
        ColorTransform::Inv => Rgba { r: 255 - c.r, g: 255 - c.g, b: 255 - c.b, a: c.a },
        ColorTransform::Gray => {
            let y = (0.299 * c.r as f64 + 0.587 * c.g as f64 + 0.114 * c.b as f64).round().clamp(0.0, 255.0) as u8;
            Rgba { r: y, g: y, b: y, a: c.a }
        }
        ColorTransform::RedMod(v) => Rgba { r: (c.r as f64 * pct(v)).round().clamp(0.0, 255.0) as u8, ..c },
        ColorTransform::GreenMod(v) => Rgba { g: (c.g as f64 * pct(v)).round().clamp(0.0, 255.0) as u8, ..c },
        ColorTransform::BlueMod(v) => Rgba { b: (c.b as f64 * pct(v)).round().clamp(0.0, 255.0) as u8, ..c },
    }
}

fn to_lin(v: u8) -> f64 {
    let v = v as f64 / 255.0;
    if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
}
fn from_lin(v: f64) -> f64 {
    let v = v.clamp(0.0, 1.0);
    if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }
}
fn map_linear(c: Rgba, f: impl Fn(f64) -> f64) -> Rgba {
    Rgba::from_f64(from_lin(f(to_lin(c.r))), from_lin(f(to_lin(c.g))), from_lin(f(to_lin(c.b))), c.a as f64 / 255.0)
}
