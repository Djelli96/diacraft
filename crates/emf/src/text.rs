//! Letters as EMF text where a GDI font can say them, else outlines.
//!
//! **When a run is text.** Its letters and glyphs are one for one in reading order and are the face's own glyphs for their characters, its colour is
//! opaque, it is neither stretched, mirrored nor slanted, it has no made-up bold or slant, every glyph stands on one baseline, and its em is at least
//! a twip. GDI text in `GM_COMPATIBLE` mode can turn but not mirror, slant or stretch, so such a run answers `false` and the walk draws its outlines.
//!
//! **Where the letters go.** The reference point is the first glyph's origin; each character's advance comes from the rounded places of the
//! glyphs along the baseline, not from rounded steps, so a paster that draws another face keeps every letter where DiaCraft laid it. A
//! control character is not written: the run is split around it, and each piece is its own record.

use diacraft_color::Rgba;
use diacraft_render::TextRun;
use kurbo::{Affine, Point, Rect, Vec2};

use crate::limits::{MAX_TEXT_UNITS, MAX_TWIPS};
use crate::num::{advances, color_ref, round_within};
use crate::records::{Out, ty};
use crate::target::EmfTarget;

/// The most UTF-16 units of a face's family name a `LogFont` holds, its NUL aside.
const MAX_FAMILY_UNITS: usize = 31;
/// `DesignVector`'s signature (MS-EMF §2.2.3).
const DESIGN_VECTOR: u32 = 0x0800_7664;
/// `PitchAndFamily` for a monospace, a serif and any other face (MS-WMF §2.2.2.14).
const MODERN_FIXED: u8 = 0x31;
const ROMAN_VARIABLE: u8 = 0x12;
const SWISS_VARIABLE: u8 = 0x22;
/// `EmrText`'s offset to the string, from the record's start (MS-EMF §2.3.5.8, §2.2.5).
const OFF_STRING: usize = 76;

/// A font the writer makes: what its `LogFont` says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FontKey {
    height: i32,
    escapement: i32,
    weight: i32,
    italic: bool,
    pitch: u8,
    family: Vec<u16>,
}

/// The generic family to fall back on, a guess from the face's name: the SVG writer's.
fn pitch_and_family(family: &str) -> u8 {
    let k = family.to_ascii_lowercase();
    if ["mono", "courier", "hack", "consolas", "cousine", "typewriter"].iter().any(|m| k.contains(m)) {
        MODERN_FIXED
    } else if (k.contains("serif") && !k.contains("sans"))
        || ["times", "tinos", "georgia", "cambria", "caladea", "garamond", "palatino"].iter().any(|m| k.contains(m))
    {
        ROMAN_VARIABLE
    } else {
        SWISS_VARIABLE
    }
}

/// `EMR_EXTCREATEFONTINDIRECTW` of `key` in `slot`, in its `LogFontExDv` form: 368 bytes.
pub(crate) fn write_font(out: &mut Out, slot: u32, key: &FontKey) {
    let Some(mut r) = out.rec(ty::EXTCREATEFONTINDIRECTW, 4 + 92 + 256 + 8) else {
        return;
    };
    r.u32(slot);
    r.i32(key.height).i32(0).i32(key.escapement).i32(key.escapement).i32(key.weight);
    // Italic, underline, strike-out, DEFAULT_CHARSET, and the default precisions and quality.
    r.bytes(&[u8::from(key.italic), 0, 0, 1, 0, 0, 0, key.pitch]);
    for i in 0..32 {
        r.u16(key.family.get(i).copied().unwrap_or(0));
    }
    // The full name, the style and the script, all empty.
    r.zeros(256);
    r.u32(DESIGN_VECTOR).u32(0);
}

/// One piece of a run, written as one record: its reference point, its UTF-16 units and their advances.
struct Piece {
    at: [i32; 2],
    units: Vec<u16>,
    advances: Vec<i32>,
}

/// A run as written: its font, its pieces and its colour, kept to be drawn again over a see-through fill (as amends
/// it).
pub(crate) struct Written {
    key: FontKey,
    pieces: Vec<Piece>,
    pub(crate) color: Rgba,
}

impl Written {
    /// The UTF-16 units of all its pieces.
    pub(crate) fn units(&self) -> usize {
        self.pieces.iter().map(|p| p.units.len()).sum()
    }

    /// A box in twips that holds every letter, however the run is turned: about each piece's reference point, its advances and an em on
    /// every side.
    fn bbox(&self) -> Rect {
        let em = f64::from(self.key.height.unsigned_abs());
        let mut out: Option<Rect> = None;
        for p in &self.pieces {
            let reach = p.advances.iter().map(|a| f64::from(a.unsigned_abs())).sum::<f64>() + em;
            let (x, y) = (f64::from(p.at[0]), f64::from(p.at[1]));
            let r = Rect::new(x - reach, y - reach, x + reach, y + reach);
            out = Some(out.map_or(r, |o| o.union(r)));
        }
        out.unwrap_or(Rect::ZERO)
    }

    /// Each piece's band, what the covers must hold for the run to be hidden (*Text a cover hides*): its four corners in twips,
    /// in the run's own frame. Along the baseline it runs from half an em before the reference point to half an em past the piece's end, or
    /// from a glyph's place that lies before the point or past the end; across it, one em on each side. It is far tighter than the box of the
    /// run ([`Self::bbox`]), which holds the run however it turns.
    pub(crate) fn bands(&self) -> Vec<[Point; 4]> {
        let em = f64::from(self.key.height.unsigned_abs());
        // The font's angle is counterclockwise as seen, and y runs down.
        let (sin, cos) = (f64::from(self.key.escapement) * std::f64::consts::PI / 1800.0).sin_cos();
        let (along, across) = (Vec2::new(cos, -sin), Vec2::new(sin, cos));
        self.pieces
            .iter()
            .map(|p| {
                // A glyph's place is the sum of the advances before it, and the end the sum of them all.
                let (mut place, mut lo, mut hi) = (0i64, 0i64, 0i64);
                for a in &p.advances {
                    (lo, hi) = (lo.min(place), hi.max(place));
                    place = place.saturating_add(i64::from(*a));
                }
                hi = hi.max(place);
                let (lo, hi) = (lo as f64 - em / 2.0, hi as f64 + em / 2.0);
                let at = Point::new(f64::from(p.at[0]), f64::from(p.at[1]));
                let corner = |a: f64, c: f64| at + along * a + across * c;
                [corner(lo, -em), corner(hi, -em), corner(hi, em), corner(lo, em)]
            })
            .collect()
    }
}

/// Draws `w` again in `color`: its font, the colour and its records, as it was first written.
pub(crate) fn redraw(t: &mut EmfTarget, w: &Written, color: Rgba) {
    for piece in &w.pieces {
        t.select_font(w.key.clone());
        t.set_text_color(color_ref(color));
        write_text(t, piece);
    }
}

/// A glyph checked for text: its character, and its place along the baseline from the first glyph, in twips.
struct Letter {
    c: char,
    origin: Point,
    along: f64,
    advance: f64,
}

/// The run's letters, or `None` when it is not one glyph to a letter in reading order, in the face's own glyphs, on one baseline.
fn letters(run: &TextRun<'_>, len: f64) -> Option<Vec<Letter>> {
    let first = run.glyphs.first()?;
    let mut out = Vec::with_capacity(run.glyphs.len());
    let mut previous_end = 0usize;
    for (i, g) in run.glyphs.iter().enumerate() {
        if g.chars.end.checked_sub(g.chars.start) != Some(1) || (i > 0 && g.chars.start < previous_end) {
            return None;
        }
        previous_end = g.chars.end;
        let text = run.source.slice(&g.chars)?;
        let mut chars = text.chars();
        let (Some(c), None) = (chars.next(), chars.next()) else {
            return None;
        };
        if !(g.x.is_finite() && g.y.is_finite() && g.advance.is_finite()) {
            return None;
        }
        if !c.is_control() && (g.gid == 0 || run.face.glyph_for(c) != g.gid) {
            return None;
        }
        if ((g.y - first.y) * len).abs() > 0.5 {
            return None;
        }
        out.push(Letter { c, origin: Point::new(g.x, g.y), along: (g.x - first.x) * len, advance: g.advance * len });
    }
    Some(out)
}

/// The pieces of the run between its control characters, each at most [`MAX_TEXT_UNITS`] units: `to_twips` takes the block's frame to twips.
fn pieces(letters: &[Letter], to_twips: Affine) -> Option<Vec<Piece>> {
    let mut out = Vec::new();
    let mut group: Vec<&Letter> = Vec::new();
    let mut units = 0usize;
    let close = |group: &mut Vec<&Letter>, out: &mut Vec<Piece>| -> Option<()> {
        let Some(head) = group.first() else {
            return Some(());
        };
        let at = to_twips * head.origin;
        let at = [round_within(at.x, MAX_TWIPS)?, round_within(at.y, MAX_TWIPS)?];
        let mut places = Vec::with_capacity(group.len());
        for l in group.iter() {
            places.push(round_within(l.along - head.along, MAX_TWIPS)?);
        }
        let tail = group.last()?;
        let end = round_within(tail.along - head.along + tail.advance, MAX_TWIPS)?;
        let steps = advances(&places, end);
        let mut piece = Piece { at, units: Vec::new(), advances: Vec::new() };
        for (l, a) in group.iter().zip(steps) {
            let mut buf = [0u16; 2];
            for (k, u) in l.c.encode_utf16(&mut buf).iter().enumerate() {
                piece.units.push(*u);
                // A pair's first unit takes the advance and its second none (the reader adds them).
                piece.advances.push(if k == 0 { a } else { 0 });
            }
        }
        out.push(piece);
        group.clear();
        Some(())
    };
    for l in letters {
        if l.c.is_control() {
            close(&mut group, &mut out)?;
            units = 0;
            continue;
        }
        let n = l.c.len_utf16();
        if units + n > MAX_TEXT_UNITS {
            close(&mut group, &mut out)?;
            units = 0;
        }
        group.push(l);
        units += n;
    }
    close(&mut group, &mut out)?;
    Some(out)
}

/// Writes `run` as text and answers `true`, or answers `false` and writes nothing. `to_px` takes paper inches to twips.
pub(crate) fn write_run(t: &mut EmfTarget, run: &TextRun<'_>, to_px: Affine) -> bool {
    let face = run.face;
    let family: Vec<u16> = face.family().encode_utf16().collect();
    if face.is_null()
        || face.is_broken()
        || family.is_empty()
        || family.len() > MAX_FAMILY_UNITS
        || face.family().chars().any(char::is_control)
        || run.color.a != 255
        || !run.x_scale.is_finite()
        || (run.x_scale - 1.0).abs() > 1.0e-6
        // A made-up bold or slant (the renderer hands it over with the run) is no GDI font's to say: its outlines draw it.
        || !(run.embolden == 0.0 && run.slant == 0.0)
    {
        return false;
    }
    // The block's frame to twips: a turn and an even scale, with no mirror and no slant.
    let to_twips = to_px * run.to_paper;
    let [a, b, c, d, _, _] = to_twips.as_coeffs();
    let len = a.hypot(b);
    if !(len.is_finite() && len > 0.0) || (c - b).abs() > 1.0e-6 * len || (d + a).abs() > 1.0e-6 * len {
        return false;
    }
    let em = run.size * len;
    if !(em.is_finite() && em >= 1.0) {
        return false;
    }
    let Some(height) = round_within(em, MAX_TWIPS) else {
        return false;
    };
    let Some(letters) = letters(run, len) else {
        return false;
    };
    let Some(pieces) = pieces(&letters, to_twips) else {
        return false;
    };
    // The baseline's angle in tenths of a degree, counterclockwise as seen, 0 to 3599.
    let tenths = ((-b).atan2(a).to_degrees() * 10.0).round();
    let escapement = if tenths.is_finite() { (tenths as i32).rem_euclid(3600) } else { 0 };
    let weight = if face.weight() == 0 { 400 } else { i32::from(face.weight()) };
    let key = FontKey { height: -height, escapement, weight, italic: face.is_italic(), pitch: pitch_and_family(face.family()), family };
    let written = Written { key, pieces, color: run.color };
    // In an EMF+ Dual file a run is GDI only, in a GetDC section, as the reference app writes its own text (owner ruling 2026-11-30, Q43-A
    // revised): both kinds of player draw it once, and there is no EMF+ text.
    t.gdi_only();
    redraw(t, &written, run.color);
    let bbox = written.bbox();
    t.scene.text(written, bbox);
    true
}

/// `EMR_EXTTEXTOUTW` of one piece.
fn write_text(t: &mut EmfTarget, piece: &Piece) {
    let n = piece.units.len();
    let string = (n * 2).next_multiple_of(4);
    let (tw, th) = t.twips();
    // The reader keeps and reads each letter.
    if !t.out.charge_reader(n as u64, n as u64) {
        return;
    }
    let Some(mut r) = t.out.rec(ty::EXTTEXTOUTW, OFF_STRING - 8 + string + n * 4) else {
        return;
    };
    r.i32(0).i32(0).i32(tw.saturating_sub(1) as i32).i32(th.saturating_sub(1) as i32);
    // GM_COMPATIBLE, and hundredths of a millimetre to a twip on each axis.
    r.u32(1).f32(2540.0 / 1440.0).f32(2540.0 / 1440.0);
    let count = u32::try_from(n).unwrap_or(0);
    r.i32(piece.at[0]).i32(piece.at[1]).u32(count).u32(OFF_STRING as u32).u32(0);
    r.i32(0).i32(0).i32(0).i32(0);
    r.u32(u32::try_from(OFF_STRING + string).unwrap_or(0));
    for u in &piece.units {
        r.u16(*u);
    }
    r.zeros(string - n * 2);
    for a in &piece.advances {
        r.i32(*a);
    }
    drop(r);
    t.painted = true;
}

#[cfg(test)]
impl Written {
    /// A black run for the tests: an em of `em` twips at `escapement` tenths of a degree, and a piece of one letter an advance for each of
    /// `pieces`, which gives its reference point and its advances.
    pub(crate) fn sample(em: i32, escapement: i32, pieces: &[([i32; 2], &[i32])]) -> Written {
        let key = FontKey { height: -em, escapement, weight: 400, italic: false, pitch: SWISS_VARIABLE, family: vec![u16::from(b'a')] };
        let pieces = pieces.iter().map(|&(at, advances)| Piece { at, units: vec![0x61; advances.len()], advances: advances.to_vec() }).collect();
        Written { key, pieces, color: Rgba { r: 0, g: 0, b: 0, a: 255 } }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn corners(w: &Written) -> Vec<Vec<(f64, f64)>> {
        w.bands().iter().map(|b| b.iter().map(|p| (p.x, p.y)).collect()).collect()
    }

    /// The numbers of the four letters of the text vectors: reference point (360, 360), em 240, places 0, 144, 259 and 360
    /// and the end 533 twips.
    #[test]
    fn a_band_reaches_half_an_em_past_the_ends_and_an_em_across() {
        let w = Written::sample(240, 0, &[([360, 360], &[144, 115, 101, 173])]);
        assert_eq!(corners(&w), vec![vec![(240.0, 120.0), (1013.0, 120.0), (1013.0, 600.0), (240.0, 600.0)]]);
    }

    /// A quarter turn counterclockwise: the baseline runs up the page, so the band does too ((c)).
    #[test]
    fn a_turned_run_s_band_turns_with_it() {
        let w = Written::sample(240, 900, &[([1440, 2160], &[144, 115, 101, 173])]);
        let got = corners(&w);
        let want = [(1200.0, 2280.0), (1200.0, 1507.0), (1680.0, 1507.0), (1680.0, 2280.0)];
        assert!(got[0].iter().zip(want).all(|(g, w)| (g.0 - w.0).abs() < 1.0e-6 && (g.1 - w.1).abs() < 1.0e-6), "{got:?}");
    }

    /// A glyph whose place lies before the reference point stretches the band to that place; each piece has its own band.
    #[test]
    fn a_band_reaches_a_glyph_placed_before_the_point_and_each_piece_has_one() {
        // Places 0 and -100, the end -50: the lowest place is -100, and the end and the point lie at -50 and 0.
        let w = Written::sample(240, 0, &[([1000, 1000], &[-100, 50]), ([2000, 1000], &[100])]);
        assert_eq!(
            corners(&w),
            vec![
                vec![(780.0, 760.0), (1120.0, 760.0), (1120.0, 1240.0), (780.0, 1240.0)],
                vec![(1880.0, 760.0), (2220.0, 760.0), (2220.0, 1240.0), (1880.0, 1240.0)],
            ]
        );
    }

    #[test]
    fn the_generic_family_is_guessed_from_the_name() {
        assert_eq!(pitch_and_family("Liberation Mono"), MODERN_FIXED);
        assert_eq!(pitch_and_family("Noto Serif"), ROMAN_VARIABLE);
        assert_eq!(pitch_and_family("Noto Sans"), SWISS_VARIABLE);
        assert_eq!(pitch_and_family("Quillsans"), SWISS_VARIABLE);
    }
}
