//! **The PNG that stands for an SVG or a WebP picture, made in this one place** (owner ruling of 2026-12-04).
//! `odg` and `vsdx` draw nothing, so the engine draws the PNG and
//! hands it to both writers in the drawing's stand-ins (`diacraft_doc::standin::StandIns`); the renderer shows the same PNG.
//!
//! * **A WebP** is decoded and encoded as a PNG of its own size.
//! * **An SVG** is read by DiaCraft's SVG reader (`diacraft_svg::read`, with its budgets) and drawn by the renderer at the frame's size on
//!   paper, 150 pixels to the inch, the longer side at most 4,096 pixels, on a transparent ground. A drawing of nothing is a transparent PNG.
//! * **What cannot be drawn** (a reader's refusal, a budget passed, a WebP that does not decode) is the renderer's placeholder, a pale box
//!   with a cross, at the frame's size, and a save says, once for each picture, which shapes got one: the first by name and how many more. Nothing is refused for it.
//! * **A PNG a file held is kept** (`StandIns::from_file`): a save writes it again and draws nothing.
//! * **Bounds.** An open draws within [`OPEN`], so that a drawing of many pictures opens as fast and holds as little: a picture past it has no
//!   stand-in and shows the renderer's placeholder; a save draws its PNG for the file it writes. A save draws within [`SAVE`]; a picture past
//!   that gets a small placeholder and is noted.

use std::borrow::Cow;
use std::collections::HashMap;
use std::io::Cursor;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::time::Duration;

use diacraft_doc::standin::{Original, StandIns, stand_in_pixels};
use diacraft_doc::{Document, MAX_SHAPE_DEPTH, Media, Owner, Shape, ShapeList, ShapeRef, SheetRef};
use diacraft_render::export::{encode_png, unpremultiply};
use diacraft_render::{Limits, Renderer, SkipKind, View};
use kurbo::Affine;
// std's `Instant` panics in the browser, where the web build saves these formats.
use web_time::Instant;

use crate::draw::Reader;

/// What one call may draw: the pictures, the pixels they have between them, the bytes of the originals it reads, the time each may take and
/// the time all of them may take.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Bounds {
    pub drawn: usize,
    pub pixels: u64,
    pub input: u64,
    pub frame: Duration,
    pub total: Duration,
}

/// The bounds of an open or a paste: 128 pictures, 16 million pixels (some 64 MiB of RGBA at the most), 8 MiB of originals, a second for each and
/// two seconds for all of them.
pub(crate) const OPEN: Bounds =
    Bounds { drawn: 128, pixels: 16 * 1024 * 1024, input: 8 * 1024 * 1024, frame: Duration::from_secs(1), total: Duration::from_secs(2) };
/// The bounds of a save: 1,024 pictures, 64 million pixels, 256 MiB of originals, 10 seconds for each and a minute for all of them.
pub(crate) const SAVE: Bounds =
    Bounds { drawn: 1024, pixels: 64 * 1024 * 1024, input: 256 * 1024 * 1024, frame: Duration::from_secs(10), total: Duration::from_secs(60) };

/// The most pixels of a WebP that is decoded.
const MAX_WEBP_PIXELS: u64 = 64 * 1024 * 1024;
/// The size of the placeholder given past the bounds of a call.
const SMALL: (u32, u32) = (64, 64);
/// A PNG of one pale pixel, written out whole: what stands where even the placeholder could not be encoded, so that a part is never empty.
const ONE_PALE_PIXEL: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01,
    0x08, 0x06, 0x00, 0x00, 0x00, 0x1f, 0x15, 0xc4, 0x89, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x44, 0x41, 0x54, 0x78, 0xda, 0x63, 0x78, 0xf1, 0xe2, 0xc5,
    0x7f, 0x00, 0x09, 0x2c, 0x03, 0xb8, 0xbe, 0xc2, 0x6b, 0x45, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
];

/// A picture that could not be drawn: a shape that shows it, in words, how many more do, and its kind. One for a picture, whatever the number of shapes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Failure {
    pub shape: String,
    pub more: u64,
    pub kind: Original,
}

impl Failure {
    /// The shapes that show the picture, in words.
    fn shapes(&self) -> String {
        let first = crate::shown(&self.shape, 80);
        match self.more {
            0 => first,
            1 => format!("{first} and 1 more shape"),
            n => format!("{first} and {n} more shapes"),
        }
    }
}

/// A picture that needs a stand-in: the largest frame that shows it, in pixels, and the shapes that do.
struct Wanted {
    media: Arc<Media>,
    kind: Original,
    size: (u32, u32),
    /// The name of the first shape that shows it, and how many more do.
    first: String,
    more: u64,
}

/// Draws a stand-in for each SVG and WebP picture of `doc` that has none, within `bounds`, so that the pictures show. What cannot be drawn
/// shows the placeholder; what the bounds leave out has none, and a save draws it for its file. Returns what it spent.
pub(crate) fn fill(doc: &mut Document, bounds: Bounds) -> Budget {
    fill_owners(doc, &owners_of(doc), bounds)
}

/// Draws the PNG that stands for each SVG and WebP picture of a drawing that was read outside a session, within the bounds of a save, as an
/// export from the command line needs it: a session draws them itself when it opens a drawing.
pub fn draw_stand_ins(doc: &mut Document) {
    fill(doc, SAVE);
}

/// [`fill`] of the pictures of one page: what a paste puts on it.
pub(crate) fn fill_page(doc: &mut Document, page: u32, bounds: Bounds) -> Budget {
    fill_owners(doc, &[Owner::Page(page)], bounds)
}

/// [`fill`] of the one picture `media`, which a shape of `page` shows: whether its stand-in is the picture (`true`, and for one the drawing held already) or the placeholder (`false`), and
/// `None` when `bounds` leave it out, so that it has none.
pub(crate) fn fill_one(doc: &mut Document, page: u32, media: &Arc<Media>, bounds: Bounds) -> Option<bool> {
    if doc.stand_ins.png(media).is_some() {
        return Some(true);
    }
    let w = wanted(doc, &[Owner::Page(page)], |_, of| Arc::ptr_eq(of, media)).pop()?;
    let mut budget = Budget::new(bounds);
    if !budget.admit(&w) {
        return None;
    }
    let (png, drawn) = budget.draw(&w);
    doc.stand_ins.insert(w.media, png, false);
    Some(drawn)
}

fn fill_owners(doc: &mut Document, owners: &[Owner], bounds: Bounds) -> Budget {
    let wanted = wanted(doc, owners, |stand_ins, media| stand_ins.png(media).is_none());
    let mut budget = Budget::new(bounds);
    for w in wanted {
        if !budget.admit(&w) {
            continue;
        }
        let (png, _) = budget.draw(&w);
        doc.stand_ins.insert(w.media, png, false);
    }
    budget
}

/// What a save says of each picture of `failed` in an `.odg`: the placeholder stands beside the original, which is kept.
pub(crate) fn odg_words(failed: &[Failure]) -> impl Iterator<Item = String> + '_ {
    failed.iter().map(|f| {
        let kind = if f.kind == Original::Svg { "SVG" } else { "WebP" };
        format!("the picture of {} could not be drawn for an .odg file: a placeholder stands beside its {kind}", f.shapes())
    })
}

/// What a save says of each picture of `failed` in a VSDX file (the words).
pub(crate) fn vsdx_words(failed: &[Failure]) -> impl Iterator<Item = String> + '_ {
    failed.iter().map(|f| {
        let kind = if f.kind == Original::Svg { "SVG" } else { "WebP" };
        format!("the picture of {} could not be drawn for a VSDX file: its {kind} rides as DiaCraft's own data", f.shapes())
    })
}

/// `doc` with a stand-in for each SVG and WebP picture, as the writers of `.odg` and VSDX files take it, and the pictures that could not be drawn.
/// A stand-in a file held is kept; every other is drawn at the size its frame has now. `None` when `doc` holds no such picture.
pub(crate) fn for_writer(doc: &Document) -> Option<(Document, Vec<Failure>)> {
    let wanted = wanted(doc, &owners_of(doc), |stand_ins, media| !stand_ins.from_file(media));
    if wanted.is_empty() {
        return None;
    }
    let mut out = doc.clone();
    let mut budget = Budget::new(SAVE);
    let mut failed = Vec::new();
    for w in wanted {
        let (png, drawn) = if budget.admit(&w) { budget.draw(&w) } else { (budget.skipped(), false) };
        if !drawn {
            failed.push(Failure { shape: w.first, more: w.more, kind: w.kind });
        }
        out.stand_ins.insert(w.media, png, false);
    }
    Some((out, failed))
}

/// [`for_writer`] of a drawing held either way: the drawing the writer takes (the one given when it holds no such picture) and the pictures
/// that could not be drawn.
pub(crate) fn for_writer_of(doc: Cow<'_, Document>) -> (Cow<'_, Document>, Vec<Failure>) {
    match for_writer(&doc) {
        Some((drawn, failed)) => (Cow::Owned(drawn), failed),
        None => (doc, Vec::new()),
    }
}

/// The pages and masters of `doc`.
fn owners_of(doc: &Document) -> Vec<Owner> {
    doc.pages.iter().map(|p| Owner::Page(p.id)).chain(doc.masters.iter().map(|m| Owner::Master(m.id))).collect()
}

/// Whether any shape of `owners` shows an SVG or a WebP picture.
fn holds_any(doc: &Document, owners: &[Owner]) -> bool {
    let mut stack: Vec<&ShapeList> = owners.iter().filter_map(|o| doc.shapes_of(*o)).collect();
    while let Some(list) = stack.pop() {
        for shape in list.iter() {
            if picture(shape).is_some() {
                return true;
            }
            if !shape.children.is_empty() {
                stack.push(&shape.children);
            }
        }
    }
    false
}

/// The SVG or WebP picture a shape shows itself.
fn picture(shape: &Shape) -> Option<(&Arc<Media>, Original)> {
    let media = shape.foreign.as_ref()?.picture.as_ref()?;
    Original::of_media(media).map(|kind| (media, kind))
}

/// The pictures of `owners` that `needs` a stand-in, each once, with the largest frame that shows it.
fn wanted(doc: &Document, owners: &[Owner], needs: impl Fn(&StandIns, &Arc<Media>) -> bool) -> Vec<Wanted> {
    // The walk that reads cells is made only for a drawing that holds such a picture.
    if !holds_any(doc, owners) {
        return Vec::new();
    }
    let reader = Reader::new(doc);
    let mut out: Vec<Wanted> = Vec::new();
    let mut by_media: HashMap<usize, usize> = HashMap::new();
    for &owner in owners {
        let Some(list) = doc.shapes_of(owner) else { continue };
        // Drawing units to a paper inch.
        let sheet = match owner {
            Owner::Page(id) => SheetRef::Page(id),
            Owner::Master(id) => SheetRef::Master(id),
        };
        let (paper, drawing) = (reader.number(&sheet, "PageScale"), reader.number(&sheet, "DrawingScale"));
        let scale = drawing / paper;
        let scale = if paper > 0.0 && drawing > 0.0 && scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
        let mut stack: Vec<(&ShapeList, Vec<u32>)> = vec![(list, Vec::new())];
        while let Some((list, prefix)) = stack.pop() {
            for (at, shape) in list.iter().enumerate() {
                let mut path = prefix.clone();
                path.push(u32::try_from(at).unwrap_or(u32::MAX));
                if let Some((media, kind)) = picture(shape)
                    && needs(&doc.stand_ins, media)
                {
                    let of = SheetRef::Shape(ShapeRef { owner, path: path.clone() });
                    let size = stand_in_pixels(reader.number(&of, "Width") / scale, reader.number(&of, "Height") / scale);
                    match by_media.get(&Arc::as_ptr(media).addr()).and_then(|slot| out.get_mut(*slot)) {
                        Some(w) => {
                            if u64::from(size.0) * u64::from(size.1) > u64::from(w.size.0) * u64::from(w.size.1) {
                                w.size = size;
                            }
                            w.more = w.more.saturating_add(1);
                        }
                        None => {
                            let first =
                                shape.name_u.as_deref().or(shape.name.as_deref()).map_or_else(|| format!("Sheet.{}", shape.id), str::to_owned);
                            by_media.insert(Arc::as_ptr(media).addr(), out.len());
                            out.push(Wanted { media: Arc::clone(media), kind, size, first, more: 0 });
                        }
                    }
                }
                if !shape.children.is_empty() && path.len() < MAX_SHAPE_DEPTH {
                    stack.push((&shape.children, path));
                }
            }
        }
    }
    out
}

/// What a call has drawn, of its bounds.
pub(crate) struct Budget {
    bounds: Bounds,
    /// When the call began.
    since: Instant,
    /// The pictures drawn.
    pub drawn: usize,
    /// The pixels of the pictures drawn.
    pub pixels: u64,
    /// The bytes of the originals read.
    pub input: u64,
}

impl Budget {
    fn new(bounds: Bounds) -> Budget {
        Budget { bounds, since: Instant::now(), drawn: 0, pixels: 0, input: 0 }
    }

    /// Whether `w` is within what is left, and takes it when it is. An SVG costs the pixels of its frame; a WebP is decoded at its own size,
    /// which its header says, and costs those.
    fn admit(&mut self, w: &Wanted) -> bool {
        // A WebP whose header does not read gets a placeholder at the frame's size, and costs that.
        let (width, height) = match w.kind {
            Original::Svg => w.size,
            Original::Webp => webp_size(&w.media.bytes).unwrap_or(w.size),
        };
        let drawn = self.drawn.saturating_add(1);
        let pixels = self.pixels.saturating_add(u64::from(width).saturating_mul(u64::from(height)));
        let input = self.input.saturating_add(w.media.bytes.len() as u64);
        let late = self.since.elapsed() >= self.bounds.total;
        if drawn > self.bounds.drawn || pixels > self.bounds.pixels || input > self.bounds.input || late {
            return false;
        }
        (self.drawn, self.pixels, self.input) = (drawn, pixels, input);
        true
    }

    /// The stand-in of `w`, and whether it is the picture (and not the placeholder).
    fn draw(&self, w: &Wanted) -> (Arc<Media>, bool) {
        // Each picture has what is left of the time of the call, and no more than its own.
        let left = self.bounds.total.saturating_sub(self.since.elapsed()).min(self.bounds.frame);
        match draw(&w.media.bytes, w.kind, w.size, left) {
            Ok(png) => (png_media(png), true),
            Err(_) => (png_media(placeholder(w.size)), false),
        }
    }

    /// The stand-in of a picture past the bounds: a small placeholder.
    fn skipped(&self) -> Arc<Media> {
        png_media(placeholder(SMALL))
    }
}

fn png_media(png: Vec<u8>) -> Arc<Media> {
    Arc::new(Media { part: Arc::from(""), content_type: Arc::from("image/png"), bytes: Arc::from(png) })
}

/// The size a WebP says it has, read from its header.
pub(crate) fn webp_size(bytes: &[u8]) -> Option<(u32, u32)> {
    catch_unwind(AssertUnwindSafe(|| image_webp::WebPDecoder::new(Cursor::new(bytes)).ok().map(|d| d.dimensions()))).ok().flatten()
}

/// The PNG of `bytes`: an SVG drawn at `size`, a WebP at its own size. A bug in drawing is an error as a refusal is.
fn draw(bytes: &[u8], kind: Original, size: (u32, u32), frame: Duration) -> Result<Vec<u8>, String> {
    catch_unwind(AssertUnwindSafe(|| match kind {
        Original::Svg => svg(bytes, size, frame),
        Original::Webp => webp(bytes),
    }))
    .unwrap_or_else(|_| Err("a bug in drawing".to_owned()))
}

/// The SVG in `bytes` drawn on a transparent ground, its viewport stretched to `size` pixels as a picture is stretched to its box.
fn svg(bytes: &[u8], (width, height): (u32, u32), frame: Duration) -> Result<Vec<u8>, String> {
    use diacraft_svg::read::{Limits as ReadLimits, ReadError, read};
    let drawing = match read(bytes, &ReadLimits::default()) {
        Ok(drawing) => drawing,
        // A drawing of nothing is a picture of nothing.
        Err(ReadError::Empty) => return encode(width, height, &vec![0; width as usize * height as usize * 4]),
        Err(why) => return Err(why.to_string()),
    };
    let (w, h) = drawing.size;
    if !(w > 0.0 && h > 0.0 && w.is_finite() && h.is_finite()) {
        return Err("a drawing of no size".to_owned());
    }
    let view = View { to_px: Affine::new([f64::from(width) / w, 0.0, 0.0, -f64::from(height) / h, 0.0, f64::from(height)]), width, height };
    let mut renderer = Renderer::with_shared_fonts(crate::measure::renderer_fonts());
    renderer.set_limits(Limits { frame_time: Some(frame), text_time: Some(frame), label_time: Some(frame), ..Limits::default() });
    renderer.set_paper(None);
    let rendered = renderer.render(&drawing.document, drawing.page, &view);
    // A drawing cut by its time is a part of the picture, not the picture. (The budgets that are counts are past what the reader takes, and an SVG has no labels of the renderer's own.)
    let refused = [SkipKind::Recovered, SkipKind::ViewRefused, SkipKind::NoSuchPage, SkipKind::FrameBudget, SkipKind::TextBudget];
    if rendered.skipped.iter().any(|s| refused.contains(&s.kind)) || rendered.width != width || rendered.height != height {
        return Err("the drawing could not be drawn".to_owned());
    }
    encode(width, height, &unpremultiply(&rendered.rgba_premul))
}

/// The WebP in `bytes` as a PNG of its own size.
fn webp(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let failed = |e: image_webp::DecodingError| format!("a WebP that does not decode: {e}");
    let mut decoder = image_webp::WebPDecoder::new(Cursor::new(bytes)).map_err(failed)?;
    let (width, height) = decoder.dimensions();
    let pixels = u64::from(width) * u64::from(height);
    if pixels == 0 || pixels > MAX_WEBP_PIXELS {
        return Err("a WebP of a size DiaCraft does not draw".to_owned());
    }
    let len = decoder.output_buffer_size().ok_or_else(|| "a WebP of a size DiaCraft does not draw".to_owned())?;
    let mut decoded = vec![0u8; len];
    decoder.read_image(&mut decoded).map_err(failed)?;
    let rgba = if decoder.has_alpha() {
        decoded
    } else {
        let mut out = Vec::with_capacity(len / 3 * 4);
        for [r, g, b] in decoded.as_chunks::<3>().0 {
            out.extend_from_slice(&[*r, *g, *b, 255]);
        }
        out
    };
    encode(width, height, &rgba)
}

fn encode(width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>, String> {
    encode_png(width, height, rgba, None).map_err(|e| e.to_string())
}

/// The renderer's placeholder of a picture it does not draw: a pale box with a gray outline and a cross.
fn placeholder((width, height): (u32, u32)) -> Vec<u8> {
    let (w, h) = (width.max(1) as usize, height.max(1) as usize);
    let mut rgba = [232u8, 232, 232, 255].repeat(w.saturating_mul(h));
    let mut put = |x: usize, y: usize, shade: u8| {
        if x < w
            && y < h
            && let Some(px) = rgba.get_mut((y * w + x) * 4..(y * w + x) * 4 + 3)
        {
            px.fill(shade);
        }
    };
    let steps = w.max(h);
    for step in 0..steps {
        let (x, y) = (step * (w - 1) / (steps - 1).max(1), step * (h - 1) / (steps - 1).max(1));
        put(x, y, 170);
        put(x, h - 1 - y, 170);
    }
    for x in 0..w {
        put(x, 0, 150);
        put(x, h - 1, 150);
    }
    for y in 0..h {
        put(0, y, 150);
        put(w - 1, y, 150);
    }
    placeholder_png(w as u32, h as u32, &rgba)
}

/// The PNG of the placeholder's pixels. A buffer of the size asked, at most 4,096 a side, encodes; should it ever not, one pale pixel stands.
fn placeholder_png(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    encode(width, height, rgba).unwrap_or_else(|_| ONE_PALE_PIXEL.to_vec())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    fn png(bytes: &[u8]) -> (u32, u32, Vec<u8>) {
        let mut reader = png::Decoder::new(Cursor::new(bytes)).read_info().unwrap();
        let mut out = vec![0; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut out).unwrap();
        out.truncate(info.buffer_size());
        (info.width, info.height, out)
    }

    /// RFC 9649: a lossless WebP of 2 by 2 pixels decodes to its pixels, at its own size whatever the frame's.
    #[test]
    fn a_webp_is_its_own_pixels_at_its_own_size() {
        let made = draw(&diacraft_testkit::picture::webp_2x2(), Original::Webp, (300, 150), SAVE.frame).unwrap();
        assert_eq!(png(&made), (2, 2, diacraft_testkit::picture::WEBP_2X2_PIXELS.to_vec()));
    }

    #[test]
    fn an_svg_is_drawn_at_the_size_given_on_a_transparent_ground() {
        let half = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 50"><rect width="50" height="50" fill="rgb(0,128,0)"/></svg>"#;
        let (w, h, px) = png(&draw(half, Original::Svg, (100, 80), SAVE.frame).unwrap());
        assert_eq!((w, h), (100, 80));
        assert_eq!(&px[(40 * 100 + 25) * 4..][..4], &[0, 128, 0, 255], "the left half is the rectangle's, stretched to the box");
        assert_eq!(px[(40 * 100 + 75) * 4 + 3], 0, "the right half is transparent");
        // A drawing of nothing is transparent, and one that is refused is not a picture.
        let (w, h, px) = png(&draw(br#"<svg xmlns="http://www.w3.org/2000/svg" width="1" height="1"/>"#, Original::Svg, (3, 2), SAVE.frame).unwrap());
        assert_eq!((w, h, px), (3, 2, vec![0; 24]));
        assert!(draw(b"<picture/>", Original::Svg, (3, 2), SAVE.frame).is_err());
        assert!(draw(b"RIFF\x16\0\0\0WEBPVP8X\x0a\0\0\0\0\0\0\0\x01\0\0\0\0\0", Original::Webp, (3, 2), SAVE.frame).is_err());
    }

    /// The bounds of a call: the pictures, the pixels and the bytes read are counted, and nothing past any of them is drawn.
    #[test]
    fn a_call_draws_within_its_bounds_and_counts_what_it_draws() {
        // A WebP that does not read costs the frame it will be a placeholder in.
        let broken =
            Wanted { media: png_media(b"RIFF\0\0\0\0WEBPnone".to_vec()), kind: Original::Webp, size: (20, 10), first: String::new(), more: 0 };
        let mut small = Budget::new(Bounds { pixels: 199, ..SAVE });
        assert!(!small.admit(&broken));
        let w = |n: usize, size: (u32, u32)| {
            let bytes = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"1\" height=\"1\">{}</svg>", " ".repeat(n));
            Wanted { media: png_media(bytes.into_bytes()), kind: Original::Svg, size, first: String::new(), more: 0 }
        };
        let len = w(0, (1, 1)).media.bytes.len() as u64;
        let mut budget = Budget::new(Bounds { drawn: 3, pixels: 100, input: 3 * len, ..SAVE });
        let mut late = Budget::new(Bounds { total: Duration::ZERO, ..SAVE });
        assert!(!late.admit(&w(0, (1, 1))), "past the time of the call");
        assert!(budget.admit(&w(0, (10, 5))) && budget.admit(&w(0, (10, 4))));
        assert!(!budget.admit(&w(0, (10, 2))), "one pixel row past 100");
        assert!(!budget.admit(&w(len as usize + 1, (1, 1))), "past the bytes");
        assert!(budget.admit(&w(0, (5, 2))));
        assert!(!budget.admit(&w(0, (1, 1))), "a fourth picture");
        assert_eq!((budget.drawn, budget.pixels, budget.input), (3, 100, 3 * len));
    }

    /// A picture whose drawing the time of the call cut off is the placeholder, not a part of the picture.
    #[test]
    fn an_svg_cut_by_its_time_is_not_a_picture() {
        let many = br#"<svg xmlns="http://www.w3.org/2000/svg" width="30" height="30"><rect width="5" height="5"/><rect x="10" width="5" height="5"/><rect x="20" width="5" height="5"/><text x="1" y="20">words</text></svg>"#;
        assert!(draw(many, Original::Svg, (30, 30), SAVE.frame).is_ok());
        assert!(draw(many, Original::Svg, (30, 30), Duration::ZERO).is_err(), "cut by the frame's time");
    }

    /// A picture that many shapes show and that cannot be drawn is one note, which says how many show it.
    #[test]
    fn one_picture_that_cannot_be_drawn_is_one_note_however_many_shapes_show_it() {
        use diacraft_doc::ForeignData;
        use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
        let media = png_media(br#"<picture xmlns="http://www.w3.org/2000/svg"/>"#.to_vec());
        let media = Arc::new(Media { content_type: Arc::from("image/svg+xml"), ..(*media).clone() });
        let mut page = PageBuilder::new();
        for id in 1..=500 {
            let foreign = ForeignData { picture: Some(Arc::clone(&media)), ..ForeignData::default() };
            page = page.shape(ShapeBuilder::new(id).kind(diacraft_doc::ShapeType::Foreign).cell("Width", "1").cell("Height", "1").foreign(foreign));
        }
        let doc = DocBuilder::new().page(1, page).build();
        let (_, failed) = for_writer(&doc).unwrap();
        let said: Vec<String> = vsdx_words(&failed).collect();
        assert_eq!(said.len(), 1, "{} notes", said.len());
        assert!(said[0].contains("Sheet.1 and 499 more shapes"), "{}", said[0]);
        let odg: Vec<String> = odg_words(&failed).collect();
        assert!(odg.len() == 1 && odg[0].contains("and 499 more shapes"), "{odg:?}");
    }

    /// An encoding that failed would still give a PNG, never no bytes.
    #[test]
    fn a_placeholder_that_cannot_be_encoded_is_still_a_png() {
        let made = placeholder_png(2, 2, &[0; 3]);
        assert_eq!(png(&made), (1, 1, vec![232, 232, 232, 255]), "{} bytes", made.len());
    }

    #[test]
    fn the_placeholder_is_the_size_asked_and_has_a_cross_and_an_outline() {
        let (w, h, px) = png(&placeholder((7, 5)));
        assert_eq!((w, h), (7, 5));
        let at = |x: usize, y: usize| px[(y * 7 + x) * 4];
        assert_eq!((at(0, 2), at(3, 0), at(3, 2), at(1, 2)), (150, 150, 170, 232));
        assert_eq!(png(&placeholder((0, 0))).0, 1);
    }
}
