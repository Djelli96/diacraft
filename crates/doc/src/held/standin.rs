//!
//! * **Which bytes** ([`Original`]): judged by the bytes. A WebP is a RIFF file with `WEBP` at bytes 8 to 11; an SVG is text whose root element
//!   is `svg` in the SVG namespace (or in none, which DiaCraft's SVG reader takes too).
//! * **The stand-in** ([`StandIns`]): the PNG that is shown, and written beside the original in `.odg` and VSDX files. A cache beside the pictures
//!   and never content: two documents are equal whatever it holds, and no format of DiaCraft's own stores it (the engine draws it again).

pub fn stand_in_pixels(width: f64, height: f64) -> (u32, u32) {
    let pixels = |inches: f64| {
        let px = inches.abs() * STAND_IN_PPI;
        if px.is_finite() { px } else { 0.0 }
    };
    let (w, h) = (pixels(width), pixels(height));
    let longer = w.max(h);
    let most = f64::from(STAND_IN_MAX_SIDE);
    let scale = if longer > most { most / longer } else { 1.0 };
    // Finite and clamped before the cast.
    let side = |v: f64| (v * scale).round().clamp(1.0, most) as u32;
    (side(w), side(h))
}

