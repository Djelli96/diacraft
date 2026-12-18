//! The text of a metafile picture as labels: the size, the place, the turn and the room of a run, laid out in the faces the drawing is set in.

use std::cell::OnceCell;
use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use craft_pathops::FillRule;
use diacraft_container::xml::xml_char;
use diacraft_fonts::{Face, FontDb, FontStyle};
use diacraft_metafile as mf;
use diacraft_svg::read::NoteKind;
use diacraft_svg::shapes::{Alt, Anchor, Axes, Colour, Ink, Item, Measured, PX_PER_IN, Paint, Run, ShapeItem, TextItem, TextLine};
use diacraft_text::{BlockFormat, CharFormat, Laid, ParaFormat, lay_out, style};
use kurbo::{Affine, BezPath, Point, Rect, Shape as _, Vec2};

use super::Map;
use super::clips::Region;
use super::notes::{Notes, Said};
use super::outline::colour;

/// How far a letter may be from where the font puts it, in ems, and still keep the font's own spacing.
const MOVED: f64 = 0.1;
/// How far a letter's width and height, as the picture stretches them, may be from one another, and how far from square, and still be the font's own. The size of a picture's frame in whole
/// millimetres makes a hundredth or two of it.
const STRETCHED: f64 = 0.03;
/// Room past the width a run is laid out at, in inches of paper, so that a width worked out again by the text block's own formula is no wider than the box.
const ROOM: f64 = 1.0e-4;

/// A run set in its font. Lengths in ems are of its own size; vectors and points are the picture's.
pub(super) struct Set {
    text: String,
    family: Option<Rc<str>>,
    flags: Flags,
    colour: Colour,
    background: Option<Colour>,
    /// What one em along the baseline is, and one em up from it.
    right: Vec2,
    up: Vec2,
    /// The reference point on the baseline, and the side of the run it is on.
    at: Point,
    anchor: Anchor,
    /// The start of the run on the baseline.
    start: Point,
    /// How wide the font sets it, where its last letter starts in the picture and how wide that letter is, in ems.
    width: f64,
    last: f64,
    last_width: f64,
    ascent: f64,
    descent: f64,
    moved: bool,
    laid: Laid,
}

#[derive(Clone, Copy)]
struct Flags {
    bold: bool,
    italic: bool,
    underline: bool,
    strike: bool,
}

/// Whether a run shows anything: a letter, or a band behind, under or through it.
fn blank(t: &mf::TextItem) -> bool {
    !t.text.chars().any(|c| !c.is_whitespace() && kept(c)) && !t.font.underline && !t.font.strike_out && !t.background.is_some_and(|b| b[3] > 0)
}

/// Whether a letter goes into a label: one a file can hold, that ends no line.
fn kept(c: char) -> bool {
    !c.is_control() && xml_char(c) && !matches!(c, '\u{2028}' | '\u{2029}')
}

/// The text of a run, with where the picture puts each letter when it says.
fn letters(t: &mf::TextItem) -> (String, Option<Vec<[f64; 2]>>) {
    match &t.placement {
        mf::Placement::Origins(at) => {
            let (text, at) = t.text.chars().zip(at).filter(|(c, _)| kept(*c)).map(|(c, p)| (c, *p)).unzip::<_, _, String, Vec<_>>();
            (text, Some(at))
        }
        mf::Placement::Flow { .. } => (t.text.chars().filter(|c| kept(*c)).collect(), None),
    }
}

/// Where each letter starts as the font sets them, in ems, for the letters that have a glyph of their own.
fn starts(laid: &Laid, count: usize) -> Vec<Option<(f64, f64)>> {
    let mut out: Vec<Option<(f64, f64)>> = vec![None; count];
    let glyphs = laid.lines.iter().take(1).flat_map(|l| &l.runs).flat_map(|r| &r.glyphs);
    for glyph in glyphs {
        let Range { start, .. } = glyph.chars;
        if let Some(slot @ None) = out.get_mut(start) {
            *slot = Some((glyph.x, glyph.advance));
        }
    }
    let left = out.iter().flatten().map(|s| s.0).fold(f64::INFINITY, f64::min);
    out.iter_mut().flatten().for_each(|s| s.0 -= left);
    out
}

/// What sets runs: the faces, asked for when the first run is set, and the ink of the glyphs looked at.
#[derive(Default)]
pub(super) struct Setter {
    fonts: OnceCell<Arc<FontDb>>,
    ink: HashMap<(u64, u32), Option<Rect>>,
}

impl Setter {
    /// The faces the drawing's text is measured in.
    fn fonts(&self) -> &FontDb {
        self.fonts.get_or_init(|| crate::measure::measure_fonts().unwrap_or_else(|| Arc::new(FontDb::bundled())))
    }

    /// Sets a run. `None` for one that shows nothing, and for one with no letters to give, which is counted.
    pub fn set(&self, t: &mf::TextItem, notes: &mut Notes) -> Option<Set> {
        if t.font.symbol {
            notes.add(Said::NoLetters);
            return None;
        }
        if blank(t) {
            return None;
        }
        let flags = Flags { bold: t.font.bold, italic: t.font.italic, underline: t.font.underline, strike: t.font.strike_out };
        let face = self.fonts().resolve(&t.font.family, FontStyle { bold: flags.bold, italic: flags.italic }).face;
        let (ascent, descent) = (face.ascent_share(), face.descent_share());
        // The size is an em, or the cell of a line: the face's ascent and descent together.
        let em = if t.cell && ascent + descent > 0.0 { t.size / (ascent + descent) } else { t.size };
        let (right, up) = (Vec2::new(t.basis[0], t.basis[1]) * em, Vec2::new(t.basis[2], t.basis[3]) * em);
        if !(right.is_finite() && up.is_finite() && right.hypot() > 0.0 && right.cross(up).abs() > 0.0) {
            return None;
        }
        let (text, origins) = letters(t);
        let laid = self.laid(&text, &t.font.family, flags);
        let starts = starts(&laid, text.chars().count());
        let lift = match t.v_align {
            mf::VAlign::Top => -ascent,
            mf::VAlign::Baseline => 0.0,
            mf::VAlign::Bottom => descent,
        };
        let width = laid.size.width;
        let (anchor, reference) = match &t.placement {
            mf::Placement::Origins(_) => (Anchor::Start, origins.as_ref().and_then(|o| o.first()).copied()?),
            mf::Placement::Flow { origin, h_align } => {
                let anchor = match h_align {
                    mf::HAlign::Left => Anchor::Start,
                    mf::HAlign::Center => Anchor::Middle,
                    mf::HAlign::Right => Anchor::End,
                };
                (anchor, *origin)
            }
        };
        let at = Point::new(reference[0], reference[1]) + up * lift;
        let start = match anchor {
            Anchor::Start => at,
            Anchor::Middle => at - right * (width / 2.0),
            Anchor::End => at - right * width,
        };
        let placed: Vec<Vec2> = origins.iter().flatten().map(|o| Vec2::new(o[0] - reference[0], o[1] - reference[1])).collect();
        let along = |v: &Vec2| v.dot(right) / right.hypot2();
        let off = |v: &Vec2| right.cross(*v) / right.cross(up);
        let moved = placed.iter().zip(&starts).any(|(v, s)| s.is_some_and(|(x, _)| (along(v) - x).abs() > MOVED || off(v).abs() > MOVED));
        Some(Set {
            text,
            family: Some(t.font.family.chars().filter(|c| kept(*c)).collect::<String>())
                .filter(|f| !f.trim().is_empty())
                .map(|f| Rc::from(f.as_str())),
            flags,
            colour: colour(t.color),
            background: t.background.filter(|b| b[3] > 0).map(colour),
            right,
            up,
            at,
            anchor,
            start,
            width,
            last: placed.last().map_or(0.0, along).max(0.0),
            last_width: if placed.is_empty() { 0.0 } else { starts.last().copied().flatten().map_or(0.0, |s| s.1) },
            ascent,
            descent,
            moved,
            laid,
        })
    }

    /// The run on one line, at a size of one inch to the em.
    fn laid(&self, text: &str, family: &str, flags: Flags) -> Laid {
        let bits = [(flags.bold, style::BOLD), (flags.italic, style::ITALIC), (flags.underline, style::UNDERLINE)];
        let bits = bits.into_iter().filter(|(on, _)| *on).fold(0, |all, (_, bit)| all | bit);
        let format = CharFormat { font: family.to_owned(), size: 1.0, style: bits, ..CharFormat::default() };
        let run = diacraft_text::Run::new(text, Arc::new(format), Arc::new(ParaFormat::default()));
        lay_out(&[run], &BlockFormat::default(), None, self.fonts())
    }

    /// The box of the ink of a run, in ems from its start.
    fn ink_of(&mut self, set: &Set) -> Option<Rect> {
        let line = set.laid.lines.first()?;
        let left = line.x;
        let mut all: Option<Rect> = None;
        for run in &line.runs {
            let k = run.size / run.face.units_per_em().max(1.0);
            for glyph in &run.glyphs {
                let Some(ink) = self.glyph(&run.face, glyph.gid) else { continue };
                let (x, y) = (glyph.x - left, glyph.y - line.baseline);
                let ink = Rect::new(x + ink.x0 * k * run.x_scale, y + ink.y0 * k, x + ink.x1 * k * run.x_scale, y + ink.y1 * k);
                all = Some(all.map_or(ink, |r| r.union(ink)));
            }
        }
        all.map(|r| Rect { x1: r.x1.max(set.last), ..r })
    }

    fn glyph(&mut self, face: &Face, gid: u32) -> Option<Rect> {
        *self.ink.entry((face.id(), gid)).or_insert_with(|| face.outline(gid).map(|path| path.bounding_box()))
    }

    /// What a run paints: its ink, or the band behind it.
    pub fn region(&mut self, set: &Set) -> Region {
        let band = set.background.is_some() || set.flags.underline || set.flags.strike;
        let ink = if band { None } else { self.ink_of(set) };
        Region { path: set.quad(ink.unwrap_or_else(|| set.band())), rule: FillRule::NonZero }
    }
}

impl Set {
    /// Whether the run is more than the band behind it.
    fn has_letters(&self) -> bool {
        self.flags.underline || self.flags.strike || self.text.chars().any(|c| !c.is_whitespace())
    }

    /// How far the run reaches, in ems: as the font sets it, or as the picture does.
    fn reach(&self) -> f64 {
        self.width.max(self.last + self.last_width)
    }

    /// The box of the line, in ems from its start.
    fn band(&self) -> Rect {
        Rect::new(0.0, -self.descent, self.reach(), self.ascent)
    }

    /// A box in ems as the picture has it.
    fn quad(&self, r: Rect) -> BezPath {
        let at = |x: f64, y: f64| self.start + self.right * x + self.up * y;
        let mut path = BezPath::new();
        path.move_to(at(r.x0, r.y0));
        path.line_to(at(r.x1, r.y0));
        path.line_to(at(r.x1, r.y1));
        path.line_to(at(r.x0, r.y1));
        path.close_path();
        path
    }

    /// The box of the line in the picture.
    pub fn room(&self) -> Rect {
        self.quad(self.band()).control_box()
    }

    /// The run as items of the maker of shapes: the band behind it, when it has one, and its label.
    pub fn items(&self, map: &Map, notes: &mut Notes) -> Vec<Item> {
        let (right, up) = (map.vector(self.right), map.vector(self.up));
        let (wide, high) = (right.hypot(), right.cross(up).abs() / right.hypot());
        let skewed = right.dot(up).abs() > STRETCHED * wide * up.hypot();
        let mirrored = right.cross(up) > 0.0;
        if self.has_letters() && ((wide - high).abs() > STRETCHED * wide.max(high) || skewed || mirrored) {
            notes.add(Said::Reader(NoteKind::TextTransform));
        }
        if self.has_letters() && self.moved {
            notes.add(Said::Reader(NoteKind::LetterPositions));
        }
        let axes = Axes { x: right, mirrored };
        let mut out = Vec::with_capacity(2);
        if let Some(background) = self.background {
            // The band ends where the picture's letters do.
            let end = if self.last > 0.0 { self.last + self.last_width } else { self.width };
            let path = map.affine() * self.quad(Rect { x1: end, ..self.band() });
            let paint = Paint { fill: Some(Ink::Solid(background)), line: None };
            out.push(Item::Shape(Box::new(ShapeItem { path, ellipse: None, axes, paint, alt: Alt::default() })));
        }
        if self.has_letters() {
            // The em's height on paper, square to the baseline.
            let size = self.right.cross(self.up).abs() / self.right.hypot() * map.lengths;
            let reach = if self.last > 0.0 { self.last * wide + self.last_width * size * map.scale } else { 0.0 };
            let width = (self.width * size * map.scale).max(reach) + ROOM * PX_PER_IN * map.scale;
            let run = Run {
                text: self.text.clone(),
                family: self.family.clone(),
                size,
                bold: self.flags.bold,
                italic: self.flags.italic,
                underline: self.flags.underline,
                strike: self.flags.strike,
                colour: self.colour,
            };
            out.push(Item::Text(Box::new(TextItem {
                lines: vec![TextLine { runs: vec![run], below: 0.0 }],
                anchor: self.anchor,
                origin: map.affine() * self.at,
                axes,
                right_to_left: false,
                letters: None,
                measured: Some(Measured { width, scale: map.scale }),
                alt: Alt::default(),
            })));
        }
        out
    }
}

impl Map {
    /// The map as one of the plane.
    pub(super) fn affine(&self) -> Affine {
        Affine::scale_non_uniform(self.x, self.y)
    }

    pub(super) fn vector(&self, v: Vec2) -> Vec2 {
        Vec2::new(v.x * self.x, v.y * self.y)
    }
}

#[cfg(test)]
mod tests;
