//! Pictures, background pages and page colours (S-R3 and S-R35 to S-R39).
//!
//! **A picture** is a data address of PNG, JPEG, GIF, BMP, WebP or SVG (S-R35, S-R37): decoded once for each distinct address of the file, checked by its first bytes against what its type
//! says, held as the bytes it decodes to (never re-encoded) and shared by every shape that shows it. It is held to [`Limits::max_picture_bytes`](crate::limits::Limits) for one and
//! [`Limits::max_media_bytes`](crate::limits::Limits) for all of them, and to [`MAX_PICTURE_PIXELS`] pixels by what its header says; the length is checked before anything is decoded.
//!
//! * **`shape=image`** is a `Foreign` shape holding the picture, sized to the box, with no fill and no line (draw.io paints an image shape's own box only by `imageBackground`
//!   and `imageBorder`, which are not read). `imageAspect` on (the default) keeps the picture's ratio inside the box, centred, by the picture cells (`ImgOffsetX`, `ImgOffsetY`,
//!   `ImgWidth`, `ImgHeight`) as formulas of the box; off, or with no size in the header, the picture is stretched. A hidden cell's picture has a box of no size, because the renderer draws a
//!   picture whatever its geometry says.
//! * **An `image` on another shape** makes the shape a group of its own outline and text with one member, the picture, `imageWidth` by `imageHeight` px, flush with the side
//!   `imageAlign` names and `imageVerticalAlign`. A `shape=image` that holds members is treated so too, its picture filling the box.
//! * **A picture named by an address** is never fetched: the shape (or the member) is a rectangle with no fill and a thin grey line, and an `http`, `https` or `mailto`
//!   address, or a plain relative path, is kept in its `Hyperlink` row. Nothing else that an address could name (a script, a file, a share) is kept.
//! * **A background page** and **a page colour** are made when the last page is read, as a link may name a page that comes later.

use std::collections::HashMap;
use std::collections::hash_map::RandomState;
use std::hash::BuildHasher;
use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, ForeignData, MAX_SHAPE_DEPTH, Media, RawAttrs, Section, Shape, ShapeList, ShapeType, Sheet, TextPart};

use super::kit::{self, length, plain, put, round9, row, text};
use super::outlines::Family;
use super::pages::{self, Layout, Names};
use super::shapes::ROOT_LINKS;
use super::{Builder, ShapeOut, cost};
use crate::cells::Cell;
use crate::decode::{self, trim_js};
use crate::error::DrawioError;
use crate::file::PageSettings;
use crate::geom::{PX_PER_IN, Pt};
use crate::html::{self, Link};
use crate::report::{Reading, Unit, page_case, warn};
use crate::style::keys::def_ref;
use crate::style::{Colour, HAlign, Key, Spec, Style, VAlign, colour};

/// The most pixels of a picture that is kept: what the renderer decodes (`diacraft_render::limits::MAX_PICTURE_PIXELS`, a crate of this layer that this one does not use).
const MAX_PICTURE_PIXELS: u64 = 64 << 20;

/// The longest address kept as a link, in bytes.
const MAX_ADDRESS_BYTES: usize = 4_096;

/// The most segments of a JPEG that are walked for its size.
const MAX_SEGMENTS: usize = 4_096;

/// The most of an SVG that is looked at for its root and its size, in bytes.
const SVG_HEAD_BYTES: usize = 64 << 10;

/// The name of the page a page's colour becomes: the writer of a draw.io file knows it by this name.
const COLOUR_PAGE_NAME: &str = "Background colour";

/// The grey of the line of a picture's placeholder.
const PLACEHOLDER_GREY: &str = "#808080";

/// The kinds of picture a data address may be (S-R37).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Png,
    Jpeg,
    Gif,
    Bmp,
    Webp,
    Svg,
}

impl Kind {
    fn of_mime(mime: &str) -> Option<Kind> {
        match mime.to_ascii_lowercase().as_str() {
            "image/png" => Some(Kind::Png),
            "image/jpeg" | "image/jpg" => Some(Kind::Jpeg),
            "image/gif" => Some(Kind::Gif),
            "image/bmp" => Some(Kind::Bmp),
            "image/webp" => Some(Kind::Webp),
            "image/svg+xml" => Some(Kind::Svg),
            _ => None,
        }
    }

    fn content_type(self) -> &'static str {
        match self {
            Kind::Png => "image/png",
            Kind::Jpeg => "image/jpeg",
            Kind::Gif => "image/gif",
            Kind::Bmp => "image/bmp",
            Kind::Webp => "image/webp",
            Kind::Svg => "image/svg+xml",
        }
    }

    fn extension(self) -> &'static str {
        match self {
            Kind::Png => "png",
            Kind::Jpeg => "jpg",
            Kind::Gif => "gif",
            Kind::Bmp => "bmp",
            Kind::Webp => "webp",
            Kind::Svg => "svg",
        }
    }

    /// Whether the first bytes are this kind's (S-R37: a picture that is not what its type says is dropped).
    fn is(self, b: &[u8]) -> bool {
        match self {
            Kind::Png => b.starts_with(b"\x89PNG\r\n\x1a\n"),
            Kind::Jpeg => b.starts_with(&[0xFF, 0xD8]),
            Kind::Gif => b.starts_with(b"GIF87a") || b.starts_with(b"GIF89a"),
            Kind::Bmp => b.starts_with(b"BM"),
            Kind::Webp => b.starts_with(b"RIFF") && b.get(8..12) == Some(b"WEBP"),
            Kind::Svg => svg_root(b).is_some(),
        }
    }
}

/// What a picture's address came to.
#[derive(Clone, Debug)]
enum Got {
    /// A picture to show, with the size in pixels its header says, when it says one.
    Held(Arc<Media>, Option<(f64, f64)>),
    TooLarge,
    Unreadable,
}

/// What the shape is to show.
#[derive(Debug)]
enum Shown {
    Picture(Arc<Media>, Option<(f64, f64)>),
    /// Nothing: the address to keep as a link, when it is one that may be.
    Placeholder(Option<String>),
}

/// What [`plan`] made of a cell's `image`, for [`apply`] to put on the shape.
#[derive(Debug)]
pub(super) struct Plan {
    shown: Shown,
}

/// A page waiting for the last page: what it names behind it and its colour.
struct Back {
    page: u32,
    /// The file's id of the page `backgroundImage` links to.
    link: Option<String>,
    colour: Option<Colour>,
    scale: f64,
}

/// What the pictures of a read keep from one cell and one page to the next.
#[derive(Default)]
pub(super) struct State {
    /// The outcomes of the addresses of this page, by where their text is: the same cell style, or the same `def`, is found without a walk of the text.
    here: HashMap<(usize, usize), Got>,
    /// The outcomes of every address of the file, by a hash of the text with two keys of its own, and its length.
    all: HashMap<(usize, u64, u64), Got>,
    keys: Option<(RandomState, RandomState)>,
    /// The bytes of the pictures held.
    media_bytes: u64,
    /// The pictures held, for the names of their parts.
    held: u32,
    /// The last shape `ID` given on this page.
    ids: u32,
    backs: Vec<Back>,
    /// The id the drawing has for the page of the file's id: the first page of an id keeps it.
    pages: HashMap<String, u32>,
}

impl State {
    /// Begins a page whose shapes have the ids up to `ids`.
    pub(super) fn start_page(&mut self, ids: u32) {
        self.here.clear();
        self.ids = ids;
    }

    fn next_id(&mut self) -> u32 {
        self.ids = self.ids.saturating_add(1);
        self.ids
    }
}

// ------------------------------------------------------------------------------------------------------------------------------------------------------------ the shape

/// Reads the `image` of a cell that has one, counting what it does not show. `defs` are the page's `def` values, which `image=def(n)` names (S-R3).
///
/// # Errors
/// The work of the decoding is past the read's budget, or the picture would not fit in the memory of the model.
pub(super) fn plan(b: &mut Builder, reading: &mut Reading<'_>, cell: &Cell, style: &Style, defs: &[String]) -> Result<Option<Plan>, DrawioError> {
    let Some(value) = style.text(Key::Image) else { return Ok(None) };
    let address = def_ref(value).and_then(|n| defs.get(n)).map_or(value, String::as_str);
    let shown = if address.get(..5).is_some_and(|head| head.eq_ignore_ascii_case("data:")) {
        match data_picture(b, reading, address)? {
            Got::Held(media, size) => Shown::Picture(media, size),
            Got::TooLarge => {
                note(b, reading, warn::PICTURE_TOO_LARGE, cell);
                Shown::Placeholder(None)
            }
            Got::Unreadable => {
                note(b, reading, warn::PICTURE_UNREADABLE, cell);
                Shown::Placeholder(None)
            }
        }
    } else {
        note(b, reading, warn::PICTURE_NOT_EMBEDDED, cell);
        Shown::Placeholder(kept_address(address))
    };
    Ok(Some(Plan { shown }))
}

fn note(b: &Builder, reading: &mut Reading<'_>, class: &'static str, cell: &Cell) {
    let label = &b.label;
    reading.note_lazy(class, || page_case(label, &cell.id));
}

/// The address that may be kept as the shape's link: `http`, `https` or `mailto` by the rule of links, or a plain relative path (draw.io's `img/lib/...`). A script, a file, a share, a
/// drive, a path from a root or one that goes up is none of these.
fn kept_address(address: &str) -> Option<String> {
    if address.len() > MAX_ADDRESS_BYTES {
        return None;
    }
    if let Some(Link::Url(url)) = html::link_of(address) {
        return Some(url);
    }
    let plain = trim_js(address);
    let relative = !plain.is_empty()
        && !plain.starts_with('/')
        && !plain.contains(['\\', ':'])
        && !plain.split('/').any(|part| part == "..")
        && plain.chars().all(|c| !c.is_control() && decode::keep_char(c));
    relative.then(|| plain.to_owned())
}

/// The picture of a data address: from the page's own memo, the file's, or decoded.
fn data_picture(b: &mut Builder, reading: &mut Reading<'_>, address: &str) -> Result<Got, DrawioError> {
    let at = (address.as_ptr() as usize, address.len());
    if let Some(got) = b.pictures.here.get(&at) {
        return Ok(got.clone());
    }
    reading.charge(Unit::StyleBytes, u64::try_from(address.len()).unwrap_or(u64::MAX))?;
    let (first, second) = b.pictures.keys.get_or_insert_with(|| (RandomState::new(), RandomState::new()));
    let key = (address.len(), first.hash_one(address), second.hash_one(address));
    let got = match b.pictures.all.get(&key) {
        Some(got) => got.clone(),
        None => {
            let got = read_data(b, reading, address)?;
            b.tally.charge(64)?;
            b.pictures.all.insert(key, got.clone());
            got
        }
    };
    b.pictures.here.insert(at, got.clone());
    Ok(got)
}

/// Decodes a data address (S-R35, S-R37) within the caps, keeping what is a picture.
fn read_data(b: &mut Builder, reading: &mut Reading<'_>, address: &str) -> Result<Got, DrawioError> {
    let Some((meta, payload)) = address.get(5..).and_then(|rest| rest.split_once(',')) else { return Ok(Got::Unreadable) };
    let mut parts = meta.split(';');
    let Some(kind) = parts.next().and_then(Kind::of_mime) else { return Ok(Got::Unreadable) };
    let base64 = parts.any(|p| p.eq_ignore_ascii_case("base64"));
    let room = u64::try_from(reading.limits.max_picture_bytes)
        .unwrap_or(u64::MAX)
        .min(reading.limits.max_media_bytes.saturating_sub(b.pictures.media_bytes));
    let svg_text = kind == Kind::Svg && !base64 && payload.starts_with('<');
    let svg_uri = kind == Kind::Svg && !base64 && payload.get(..3).is_some_and(|p| p.eq_ignore_ascii_case("%3c"));
    let length = u64::try_from(payload.len()).unwrap_or(u64::MAX);
    let bytes = if svg_text {
        if length > room {
            return Ok(Got::TooLarge);
        }
        reading.charge(Unit::UriBytes, length)?;
        payload.as_bytes().to_vec()
    } else if svg_uri {
        // A percent escape is three characters for one byte, so an address past three times the room holds more than fits.
        if length / 3 > room {
            return Ok(Got::TooLarge);
        }
        reading.charge(Unit::UriBytes, length)?;
        let Ok(text) = decode::uri_decode(payload.as_bytes()) else { return Ok(Got::Unreadable) };
        text.into_bytes()
    } else {
        reading.charge(Unit::Base64Chars, length)?;
        let characters = payload.bytes().filter(|c| !c.is_ascii_whitespace() && *c != b'=').count();
        if u64::try_from(characters).unwrap_or(u64::MAX).saturating_mul(3) / 4 > room {
            return Ok(Got::TooLarge);
        }
        let Ok(bytes) = decode::base64_forgiving(payload) else { return Ok(Got::Unreadable) };
        bytes
    };
    let len = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
    if len > room {
        return Ok(Got::TooLarge);
    }
    if !kind.is(&bytes) {
        return Ok(Got::Unreadable);
    }
    let size = size_of(kind, &bytes);
    if let Some((w, h)) = size
        && w * h > MAX_PICTURE_PIXELS as f64
    {
        return Ok(Got::TooLarge);
    }
    b.tally.charge(cost::media(bytes.len()))?;
    b.pictures.media_bytes = b.pictures.media_bytes.saturating_add(len);
    b.pictures.held = b.pictures.held.saturating_add(1);
    let part = format!("drawio/picture{}.{}", b.pictures.held, kind.extension());
    let media = Media { part: Arc::from(part), content_type: Arc::from(kind.content_type()), bytes: Arc::from(bytes) };
    Ok(Got::Held(Arc::new(media), size))
}

/// How the shape takes its picture.
#[derive(Clone, Copy, Debug)]
pub(super) struct Placing {
    /// The shape is the picture or the placeholder itself, and not a group holding it.
    pub(super) whole: bool,
    /// The cell is hidden.
    pub(super) hidden: bool,
    /// The layer its member is on, when the page has layers.
    pub(super) layer: Option<u32>,
}

/// Puts what the plan says on the shape: on `out` itself when it is to be the picture or the placeholder, or on a member that goes before the shape's other members.
///
/// # Errors
/// The member or the link would not fit in the memory of the model, or the work of it is past the read's budget.
#[allow(clippy::too_many_arguments)]
pub(super) fn apply(
    b: &mut Builder,
    reading: &mut Reading<'_>,
    out: &mut ShapeOut,
    plan: Plan,
    style: &Style,
    (w, h): (f64, f64),
    how: Placing,
    members: &mut Vec<Arc<Shape>>,
) -> Result<(), DrawioError> {
    let Placing { whole, hidden, layer } = how;
    if whole {
        match plan.shown {
            Shown::Picture(media, size) => {
                bare(&mut out.sheet);
                picture_cells(b, &mut out.sheet, style, (w, h), size, hidden)?;
                out.foreign = Some(foreign(b, media)?);
            }
            Shown::Placeholder(address) => {
                placeholder(&mut out.sheet);
                keep_link(b, &mut out.sheet, address)?;
            }
        }
        return Ok(());
    }
    let family = Family::of(style.text(Key::Shape));
    if family == Family::Image {
        // A picture shape paints no box of its own, with members or without.
        bare(&mut out.sheet);
    }
    // The picture of a `shape=image` that holds members fills its box; another's is `imageWidth` by `imageHeight` px, flush with the side `imageAlign` names.
    let ((x, y), (mw, mh)) = if family == Family::Image {
        ((w * 0.5, h * 0.5), (w, h))
    } else {
        let size = |key: Key| round9(style.num(key).filter(|n| n.is_finite()).unwrap_or(42.0).max(0.0) / PX_PER_IN);
        let (mw, mh) = (size(Key::ImageWidth), size(Key::ImageHeight));
        let x = match style.image_align() {
            HAlign::Left => mw * 0.5,
            HAlign::Center => w * 0.5,
            HAlign::Right => w - mw * 0.5,
        };
        let y = match style.image_vertical_align() {
            VAlign::Top => h - mh * 0.5,
            VAlign::Middle => h * 0.5,
            VAlign::Bottom => mh * 0.5,
        };
        ((x, y), (mw, mh))
    };
    let mut member = member(b, plan.shown, style, (x, y), (mw, mh), hidden, layer)?;
    let (bytes, items) = cost::sheet(&member.sheet);
    reading.charge(Unit::ModelItems, u64::try_from(items).unwrap_or(u64::MAX))?;
    b.tally.charge(bytes.saturating_add(cost::shape(0)))?;
    b.let_go(Arc::make_mut(&mut member.sheet), bytes, false)?;
    members.insert(0, Arc::new(member));
    Ok(())
}

/// The member of a group that is the picture, or its placeholder: `size` inches, its middle at `at` in the group's frame.
fn member(
    b: &mut Builder,
    shown: Shown,
    style: &Style,
    (x, y): (f64, f64),
    (w, h): (f64, f64),
    hidden: bool,
    layer: Option<u32>,
) -> Result<Shape, DrawioError> {
    let id = b.pictures.next_id();
    let mut sheet = Sheet { links: ROOT_LINKS, ..Sheet::default() };
    let cells = &mut sheet.cells;
    put(cells, "Width", length(w));
    put(cells, "Height", length(h));
    put(cells, "LocPinX", b.forms().length("Width*0.5", w * 0.5)?);
    put(cells, "LocPinY", b.forms().length("Height*0.5", h * 0.5)?);
    put(cells, "PinX", length(round9(x)));
    put(cells, "PinY", length(round9(y)));
    if let Some(layer) = layer {
        put(cells, "LayerMember", text(&layer.to_string()));
    }
    sheet.sections.push(frame_box(b, (w, h), hidden)?);
    let mut out = Shape::new(id);
    match shown {
        Shown::Picture(media, size) => {
            bare(&mut sheet);
            picture_cells(b, &mut sheet, style, (w, h), size, hidden)?;
            out.kind = ShapeType::Foreign;
            out.foreign = Some(foreign(b, media)?);
        }
        Shown::Placeholder(address) => {
            placeholder(&mut sheet);
            keep_link(b, &mut sheet, address)?;
            out.kind = ShapeType::Shape;
        }
    }
    sheet.fit_string_units();
    out.sheet = Arc::new(sheet);
    Ok(out)
}

/// The rectangle of a frame of `w` by `h` inches.
fn frame_box(b: &mut Builder, (w, h): (f64, f64), hidden: bool) -> Result<Arc<Section>, DrawioError> {
    let mut section = Section::new("Geometry", Some(0));
    if hidden {
        put(&mut section.cells, "NoShow", plain(1.0));
    }
    let corners = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)];
    for (i, (fx, fy)) in corners.into_iter().enumerate() {
        let mut forms = b.forms();
        let (cx, cy) = (forms.share("Width", fx, w)?, forms.share("Height", fy, h)?);
        let kind = if i == 0 { "MoveTo" } else { "LineTo" };
        section.rows.push(row(u32::try_from(i + 1).unwrap_or(u32::MAX), Some(kind), vec![("X", cx), ("Y", cy)]));
    }
    Ok(Arc::new(section))
}

/// Nothing is painted round a picture: no fill, no line and no gradient.
fn bare(sheet: &mut Sheet) {
    sheet.sections.retain(|s| s.name.as_str() != "FillGradient");
    for name in ["FillGradientEnabled", "FillGradientDir", "FillGradientAngle"] {
        sheet.remove_cell(&CellAddr::direct(name));
    }
    put(&mut sheet.cells, "FillPattern", plain(0.0));
    put(&mut sheet.cells, "LinePattern", plain(0.0));
}

/// A placeholder is a rectangle with no fill and a thin grey line.
fn placeholder(sheet: &mut Sheet) {
    bare(sheet);
    for name in ["LineColorTrans", "ShdwPattern"] {
        sheet.remove_cell(&CellAddr::direct(name));
    }
    put(&mut sheet.cells, "LinePattern", plain(1.0));
    put(&mut sheet.cells, "LineColor", text(PLACEHOLDER_GREY));
    put(&mut sheet.cells, "LineWeight", length(0.01));
}

/// The cells of a picture in a frame of `w` by `h` inches: `ImgOffsetX`, `ImgOffsetY`, `ImgWidth` and `ImgHeight`, as formulas of the box.
fn picture_cells(
    b: &mut Builder,
    sheet: &mut Sheet,
    style: &Style,
    (w, h): (f64, f64),
    size: Option<(f64, f64)>,
    hidden: bool,
) -> Result<(), DrawioError> {
    if hidden {
        for name in ["ImgOffsetX", "ImgOffsetY", "ImgWidth", "ImgHeight"] {
            put(&mut sheet.cells, name, length(0.0));
        }
        return Ok(());
    }
    let ratio = size.filter(|_| style.flag(Key::ImageAspect)).map(|(pw, ph)| round9(pw / ph)).filter(|r| r.is_finite() && *r > 0.0);
    let Some(ratio) = ratio else {
        put(&mut sheet.cells, "ImgOffsetX", length(0.0));
        put(&mut sheet.cells, "ImgOffsetY", length(0.0));
        put(&mut sheet.cells, "ImgWidth", b.forms().length("Width*1", w)?);
        put(&mut sheet.cells, "ImgHeight", b.forms().length("Height*1", h)?);
        return Ok(());
    };
    let r = kit::value(ratio).text().to_owned();
    let (iw, ih) = (w.min(h * ratio), h.min(w / ratio));
    put(&mut sheet.cells, "ImgWidth", b.forms().length(&format!("MIN(Width,Height*{r})"), iw)?);
    put(&mut sheet.cells, "ImgHeight", b.forms().length(&format!("MIN(Height,Width/{r})"), ih)?);
    put(&mut sheet.cells, "ImgOffsetX", b.forms().length("(Width-ImgWidth)*0.5", (w - iw) * 0.5)?);
    put(&mut sheet.cells, "ImgOffsetY", b.forms().length("(Height-ImgHeight)*0.5", (h - ih) * 0.5)?);
    Ok(())
}

/// The `ForeignData` of a shape that shows `media`.
fn foreign(b: &mut Builder, media: Arc<Media>) -> Result<Arc<ForeignData>, DrawioError> {
    b.tally.charge(cost::foreign())?;
    let attrs = RawAttrs::from_pairs([("ForeignType", "Bitmap")]);
    Ok(Arc::new(ForeignData { attrs, picture: Some(media), ..ForeignData::default() }))
}

/// Keeps the address of a picture that is not shown as a row of the shape's `Hyperlink`, after the wrapper's own when there is one.
fn keep_link(b: &mut Builder, sheet: &mut Sheet, address: Option<String>) -> Result<(), DrawioError> {
    let Some(address) = address else { return Ok(()) };
    b.tally.charge(cost::text_bytes(address.len()).saturating_add(cost::POINT_ROW_BYTES))?;
    let at = sheet.sections.iter().position(|s| s.name.as_str() == "Hyperlink" && s.ix.is_none());
    let name = format!("Row_{}", at.and_then(|at| sheet.sections.get(at)).map_or(0, |s| s.rows.len()).saturating_add(1));
    let new = kit::named_row(&name, vec![("Address", text(&address))]);
    match at.and_then(|at| sheet.sections.get_mut(at)) {
        Some(section) => Arc::make_mut(section).rows.push(new),
        None => {
            let mut section = Section::new("Hyperlink", None);
            section.rows.push(new);
            sheet.sections.push(Arc::new(section));
        }
    }
    Ok(())
}

// ------------------------------------------------------------------------------------------------------------------------------------------------------------ the size

fn be(b: &[u8], at: usize, n: usize) -> Option<u32> {
    b.get(at..at.checked_add(n)?).map(|s| s.iter().fold(0u32, |sum, byte| sum << 8 | u32::from(*byte)))
}

fn le(b: &[u8], at: usize, n: usize) -> Option<u32> {
    b.get(at..at.checked_add(n)?).map(|s| s.iter().rev().fold(0u32, |sum, byte| sum << 8 | u32::from(*byte)))
}

/// The pixels a picture's header says, when it says them and neither is 0.
fn size_of(kind: Kind, b: &[u8]) -> Option<(f64, f64)> {
    let (w, h) = match kind {
        Kind::Png => (b.get(12..16) == Some(b"IHDR")).then(|| Some((f64::from(be(b, 16, 4)?), f64::from(be(b, 20, 4)?)))).flatten()?,
        Kind::Gif => (f64::from(le(b, 6, 2)?), f64::from(le(b, 8, 2)?)),
        Kind::Bmp => {
            if le(b, 14, 4)? == 12 {
                (f64::from(le(b, 18, 2)?), f64::from(le(b, 20, 2)?))
            } else {
                // A height below 0 is a picture stored from the top.
                let signed = |at: usize| le(b, at, 4).map(|n| f64::from(i32::from_le_bytes(n.to_le_bytes())).abs());
                (signed(18)?, signed(22)?)
            }
        }
        Kind::Jpeg => jpeg_size(b)?,
        Kind::Webp => webp_size(b)?,
        Kind::Svg => svg_size(b)?,
    };
    (w > 0.0 && h > 0.0 && w.is_finite() && h.is_finite()).then_some((w, h))
}

/// The size of a JPEG's first frame header: the segments are walked from the start, at most [`MAX_SEGMENTS`] of them.
fn jpeg_size(b: &[u8]) -> Option<(f64, f64)> {
    let mut at = 2usize;
    for _ in 0..MAX_SEGMENTS {
        while *b.get(at)? != 0xFF {
            at = at.checked_add(1)?;
        }
        while *b.get(at)? == 0xFF {
            at = at.checked_add(1)?;
        }
        let code = *b.get(at)?;
        at = at.checked_add(1)?;
        match code {
            0x00 | 0x01 | 0xD0..=0xD7 => continue,
            0xD9 | 0xDA => return None,
            _ => {}
        }
        let len = usize::try_from(be(b, at, 2)?).ok()?;
        if len < 2 {
            return None;
        }
        if matches!(code, 0xC0..=0xCF) && !matches!(code, 0xC4 | 0xC8 | 0xCC) {
            return Some((f64::from(be(b, at.checked_add(5)?, 2)?), f64::from(be(b, at.checked_add(3)?, 2)?)));
        }
        at = at.checked_add(len)?;
    }
    None
}

/// The size of a WebP: the canvas of an extended file, or the frame of a lossy or lossless one.
fn webp_size(b: &[u8]) -> Option<(f64, f64)> {
    match b.get(12..16)? {
        b"VP8X" => Some((f64::from(le(b, 24, 3)?) + 1.0, f64::from(le(b, 27, 3)?) + 1.0)),
        b"VP8L" if b.get(20) == Some(&0x2F) => {
            let bits = le(b, 21, 4)?;
            Some((f64::from(bits & 0x3FFF) + 1.0, f64::from((bits >> 14) & 0x3FFF) + 1.0))
        }
        b"VP8 " if b.get(23..26) == Some(&[0x9D, 0x01, 0x2A]) => Some((f64::from(le(b, 26, 2)? & 0x3FFF), f64::from(le(b, 28, 2)? & 0x3FFF))),
        _ => None,
    }
}

/// What follows the name of the root element, when the first bytes are an SVG's: after the declaration, the comments and the document type, the root is `svg`, with a prefix or none.
fn svg_root(b: &[u8]) -> Option<&str> {
    let head = b.get(..b.len().min(SVG_HEAD_BYTES))?;
    let mut text = std::str::from_utf8(head).or_else(|e| std::str::from_utf8(head.get(..e.valid_up_to()).unwrap_or_default())).ok()?;
    // Each round drops one thing that stands before the root, so the rounds are at most as many as the head's bytes.
    loop {
        text = text.trim_start_matches(|c: char| c == '\u{FEFF}' || c.is_whitespace());
        let end = if text.starts_with("<?") {
            "?>"
        } else if text.starts_with("<!--") {
            "-->"
        } else if text.starts_with("<!") {
            // A document type with declarations of its own ends at the bracket that closes them.
            if text.find('[').is_some_and(|open| text.find('>').is_none_or(|close| open < close)) { "]>" } else { ">" }
        } else {
            break;
        };
        let from = text.find(end)?;
        text = text.get(from.checked_add(end.len())?..)?;
    }
    let name = text.strip_prefix('<')?;
    let end = name.find(|c: char| c.is_whitespace() || c == '>' || c == '/').unwrap_or(name.len());
    let (element, rest) = name.split_at_checked(end)?;
    let local = element.rsplit_once(':').map_or(element, |(_, local)| local);
    (local == "svg" && !rest.is_empty()).then_some(rest)
}

/// The size an SVG's root says: its `width` and `height` when they are plain or `px` numbers, else the width and height of its `viewBox`.
fn svg_size(b: &[u8]) -> Option<(f64, f64)> {
    let mut rest = svg_root(b)?;
    let (mut width, mut height, mut view) = (None, None, None);
    // The attributes of the root only, up to its `>`.
    loop {
        rest = rest.trim_start();
        if rest.is_empty() || rest.starts_with(['>', '/']) {
            break;
        }
        let Some((name, after)) = rest.split_once('=') else { break };
        if name.contains('>') {
            break;
        }
        let after = after.trim_start();
        let Some(quote) = after.chars().next().filter(|c| *c == '"' || *c == '\'') else { break };
        let Some((value, next)) = after.get(1..).and_then(|v| v.split_once(quote)) else { break };
        match name.trim() {
            "width" => width = svg_length(value),
            "height" => height = svg_length(value),
            "viewBox" => view = Some(value),
            _ => {}
        }
        rest = next;
    }
    if let (Some(w), Some(h)) = (width, height) {
        return Some((w, h));
    }
    let numbers: Vec<f64> = view?.split([' ', ',', '\t', '\n', '\r']).filter(|s| !s.is_empty()).take(5).filter_map(|s| s.parse().ok()).collect();
    match numbers.as_slice() {
        [_, _, w, h] => Some((*w, *h)),
        _ => None,
    }
}

/// A length of an SVG attribute that is a plain number or has `px` after it: a percentage or another unit says no size.
fn svg_length(value: &str) -> Option<f64> {
    let value = value.trim();
    value.strip_suffix("px").unwrap_or(value).parse().ok().filter(|n: &f64| n.is_finite() && *n > 0.0)
}

// ------------------------------------------------------------------------------------------------------------------------------------------------------------ the pages

/// What a page's `background` and `backgroundImage` say, kept until the last page is read. `source_id` is the file's id of the page, by which links name it.
///
/// # Errors
/// The record would not fit in the memory of the model.
pub(super) fn page(b: &mut Builder, reading: &mut Reading<'_>, page: u32, source_id: &str, settings: &PageSettings) -> Result<(), DrawioError> {
    if source_id.len() <= super::data::MAX_PAGE_ID && !b.pictures.pages.contains_key(source_id) {
        b.tally.charge(cost::text_bytes(source_id.len()).saturating_add(64))?;
        b.pictures.pages.insert(source_id.to_owned(), page);
    }
    let link = match settings.background_image_src.as_deref() {
        None => None,
        Some(src) => match html::link_of(src) {
            Some(Link::Page(id)) => Some(id),
            _ => {
                let label = &b.label;
                reading.note_lazy(warn::PAGE_PICTURE_DROPPED, || page_case(label, "backgroundImage"));
                None
            }
        },
    };
    let colour = settings.background.as_deref().and_then(|text| page_colour(b, reading, text));
    if link.is_some() || colour.is_some() {
        b.tally.charge(cost::text_bytes(link.as_ref().map_or(0, String::len)).saturating_add(std::mem::size_of::<Back>()))?;
        b.pictures.backs.push(Back { page, link, colour, scale: settings.page_scale });
    }
    Ok(())
}

/// The colour a page's `background` names, or `None` for white, none and the keyword for the usual colour. A value that is no colour is not read, and said.
fn page_colour(b: &Builder, reading: &mut Reading<'_>, written: &str) -> Option<Colour> {
    if written == "none" {
        return None;
    }
    match colour::parse(written) {
        Some(Spec::Colour(c)) => (c != Colour::WHITE && c.a != 0).then_some(c),
        Some(Spec::Default) => None,
        _ => {
            let label = &b.label;
            reading.note_lazy(crate::cells::warn::ATTRIBUTE_UNREADABLE, || page_case(label, "background"));
            None
        }
    }
}

/// The background pages and the page colours, when every page is read.
///
/// # Errors
/// The work of the pages is past the read's budget, or they would not fit in the memory of the model.
pub(super) fn finish(b: &mut Builder, doc: &mut Document, reading: &mut Reading<'_>) -> Result<(), DrawioError> {
    let backs = std::mem::take(&mut b.pictures.backs);
    if backs.is_empty() {
        return Ok(());
    }
    reading.charge(Unit::ModelCells, u64::try_from(doc.pages.len().saturating_add(backs.len())).unwrap_or(u64::MAX))?;
    let at: HashMap<u32, usize> = doc.pages.iter().enumerate().map(|(i, p)| (p.id, i)).collect();
    // The page each page names behind it, and whether a page is named by any.
    let mut next: HashMap<u32, u32> = HashMap::new();
    let mut named: Vec<u32> = Vec::new();
    for back in &backs {
        let Some(link) = back.link.as_deref() else { continue };
        match b.pictures.pages.get(link) {
            Some(&target) => {
                named.push(target);
                if target == back.page {
                    lost_link(reading, doc, &at, back.page);
                } else {
                    next.insert(back.page, target);
                }
            }
            None => lost_link(reading, doc, &at, back.page),
        }
    }
    for page in in_loops(&next) {
        next.remove(&page);
        lost_link(reading, doc, &at, page);
    }
    let any_background = !named.is_empty();
    for id in named {
        if let Some(page) = at.get(&id).and_then(|&i| doc.pages.get_mut(i)) {
            Arc::make_mut(page).background = true;
        }
    }
    if any_background {
        page_fields(doc, reading)?;
    }
    for (&from, &to) in &next {
        if let Some(page) = at.get(&from).and_then(|&i| doc.pages.get_mut(i)) {
            Arc::make_mut(page).back_page = Some(to);
        }
    }
    colour_pages(b, doc, reading, &at, &backs, &next)
}

/// A page that became a background page is neither numbered nor counted, so the fields that show the page's number or the count of pages, written when the page was
/// read, are given what the evaluator gives: their text and their cached value. One walk of the shapes, then one change of each shape that holds such a field.
fn page_fields(doc: &mut Document, reading: &mut Reading<'_>) -> Result<(), DrawioError> {
    let count = doc.pages.iter().filter(|p| !p.background).count();
    let mut place = 0usize;
    for at in 0..doc.pages.len() {
        let Some(page) = doc.pages.get(at) else { break };
        let number = if page.background {
            0
        } else {
            place = place.saturating_add(1);
            place
        };
        // The path of each shape that has fields, as the places in the lists from the page's down.
        let mut found: Vec<Vec<usize>> = Vec::new();
        let mut frames: Vec<(&ShapeList, usize)> = vec![(&page.shapes, 0)];
        while let Some(&(list, next)) = frames.last() {
            let Some(shape) = list.get(next) else {
                frames.pop();
                continue;
            };
            if let Some(top) = frames.last_mut() {
                top.1 = next.saturating_add(1);
            }
            reading.charge(Unit::ModelCells, 1)?;
            if shape.sheet.sections.iter().any(|s| s.name.as_str() == "Field") {
                found.push(frames.iter().map(|(_, n)| n.saturating_sub(1)).collect());
            }
            if !shape.children.is_empty() && frames.len() <= MAX_SHAPE_DEPTH {
                frames.push((&shape.children, 0));
            }
        }
        for path in found {
            let Some(shape) = doc.pages.get_mut(at).and_then(|page| shape_at(Arc::make_mut(page), &path)) else { continue };
            set_page_fields(shape, (number, count), reading)?;
        }
    }
    Ok(())
}

/// The shape of `page` at the places `path`, to change.
fn shape_at<'a>(page: &'a mut diacraft_doc::Page, path: &[usize]) -> Option<&'a mut Shape> {
    let (first, rest) = path.split_first()?;
    let mut shape = Arc::make_mut(page.shapes.get_mut(*first)?);
    for step in rest {
        shape = Arc::make_mut(shape.children.get_mut(*step)?);
    }
    Some(shape)
}

/// Gives the `PAGENUMBER()` and `PAGECOUNT()` fields of a shape the page's number and the count of pages.
fn set_page_fields(shape: &mut Shape, (number, count): (usize, usize), reading: &mut Reading<'_>) -> Result<(), DrawioError> {
    let mut shown: HashMap<u32, usize> = HashMap::new();
    let sheet = Arc::make_mut(&mut shape.sheet);
    for section in sheet.sections.iter_mut().filter(|s| s.name.as_str() == "Field") {
        let rows = &mut Arc::make_mut(section).rows;
        reading.charge(Unit::ModelItems, u64::try_from(rows.len()).unwrap_or(u64::MAX))?;
        for row in rows.iter_mut() {
            let now = match row.cells.get("Value").and_then(|c| c.formula.text()) {
                Some("PAGENUMBER()") => number,
                Some("PAGECOUNT()") => count,
                _ => continue,
            };
            let Some(ix) = row.ix else { continue };
            shown.insert(ix, now);
            if let Some(cell) = Arc::make_mut(row).cells.get_mut("Value") {
                cell.value = Some(kit::value(f64::from(u32::try_from(now).unwrap_or(u32::MAX))));
            }
        }
    }
    if let Some(text) = shape.text.as_mut() {
        let parts = &mut Arc::make_mut(text).parts;
        reading.charge(Unit::ModelItems, u64::try_from(parts.len()).unwrap_or(u64::MAX))?;
        for part in parts.iter_mut() {
            if let TextPart::Fld { ix, text } = part
                && let Some(now) = shown.get(ix)
            {
                *text = Arc::from(now.to_string());
            }
        }
    }
    Ok(())
}

fn lost_link(reading: &mut Reading<'_>, doc: &Document, at: &HashMap<u32, usize>, page: u32) {
    let name = at.get(&page).and_then(|&i| doc.pages.get(i)).map(|p| p.name.clone()).unwrap_or_default();
    reading.note_lazy(warn::BACKGROUND_LINK_DROPPED, || page_case(&name, "backgroundImage"));
}

/// The pages that are on a loop of the links `next`, each page having one link at most: a walk from each page not yet done, which stops at one that is.
fn in_loops(next: &HashMap<u32, u32>) -> Vec<u32> {
    // 1: on the walk being made; 2: done.
    let mut state: HashMap<u32, u8> = HashMap::new();
    let mut out = Vec::new();
    let mut starts: Vec<u32> = next.keys().copied().collect();
    starts.sort_unstable();
    for start in starts {
        let mut walk = Vec::new();
        let mut here = Some(start);
        while let Some(page) = here {
            match state.get(&page) {
                Some(1) => {
                    let from = walk.iter().position(|p| *p == page).unwrap_or(0);
                    out.extend(walk.get(from..).unwrap_or_default());
                    break;
                }
                Some(_) => break,
                None => {
                    state.insert(page, 1);
                    walk.push(page);
                    here = next.get(&page).copied();
                }
            }
        }
        for page in walk {
            state.insert(page, 2);
        }
    }
    out
}

/// A background page for each colour (and drawing scale) a page has and no background page of its own, with one rectangle the size of the largest of those pages.
fn colour_pages(
    b: &mut Builder,
    doc: &mut Document,
    reading: &mut Reading<'_>,
    at: &HashMap<u32, usize>,
    backs: &[Back],
    next: &HashMap<u32, u32>,
) -> Result<(), DrawioError> {
    struct Group {
        colour: Colour,
        scale: f64,
        width: f64,
        height: f64,
        pages: Vec<u32>,
    }
    let mut groups: Vec<Group> = Vec::new();
    let mut found: HashMap<(Colour, u64), usize> = HashMap::new();
    for back in backs {
        let Some(colour) = back.colour else { continue };
        let Some(page) = at.get(&back.page).and_then(|&i| doc.pages.get(i)) else { continue };
        if next.contains_key(&back.page) {
            let name = page.name.clone();
            reading.note_lazy(warn::PAGE_COLOUR_DROPPED, || page_case(&name, "background"));
            continue;
        }
        let size = |cell: &str| page.sheet.cells.get(cell).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap_or(0.0);
        let (w, h) = (size("PageWidth"), size("PageHeight"));
        let key = (colour, back.scale.to_bits());
        let i = *found.entry(key).or_insert_with(|| {
            groups.push(Group { colour, scale: back.scale, width: 0.0, height: 0.0, pages: Vec::new() });
            groups.len() - 1
        });
        if let Some(group) = groups.get_mut(i) {
            group.width = group.width.max(w);
            group.height = group.height.max(h);
            group.pages.push(back.page);
        }
    }
    if groups.is_empty() {
        return Ok(());
    }
    // The names the file's pages have are taken before the new ones are named.
    let mut names = Names::of_pages();
    for page in doc.pages.iter() {
        names.unique(page.name.to_string(), reading)?;
    }
    for group in groups {
        let name = names.unique(COLOUR_PAGE_NAME.to_owned(), reading)?;
        let added = if doc.pages.len() < reading.limits.max_pages { doc.add_page(Some(&name)).ok() } else { None };
        let Some(id) = added else {
            for page in &group.pages {
                let name = at.get(page).and_then(|&i| doc.pages.get(i)).map(|p| p.name.clone()).unwrap_or_default();
                reading.note_lazy(warn::PAGE_COLOUR_DROPPED, || page_case(&name, "background"));
            }
            continue;
        };
        reading.report.pages = reading.report.pages.saturating_add(1);
        // The page a colour adds measures as the first page that takes it as its background page.
        let taker = group.pages.first().and_then(|from| at.get(from)).and_then(|&i| reading.report.page_units.get(i)).copied().unwrap_or_default();
        reading.report.page_units.push(taker);
        let rect = colour_rectangle(b, reading, &group.colour, (group.width, group.height))?;
        let layout = Layout { origin: Pt::default(), width: group.width, height: group.height, scale: group.scale };
        if let Some(slot) = doc.pages.iter().position(|p| p.id == id).and_then(|i| doc.pages.get_mut(i)) {
            let page = Arc::make_mut(slot);
            let mut sheet = pages::page_sheet(&page.sheet, &layout);
            sheet.fit_string_units();
            let (bytes, items) = cost::sheet(&sheet);
            reading.charge(Unit::ModelItems, u64::try_from(items).unwrap_or(u64::MAX))?;
            b.tally.charge(bytes.saturating_add(cost::page(page.name.len())).saturating_add(cost::list(1)))?;
            page.sheet = Arc::new(sheet);
            page.background = true;
            page.shapes = diacraft_doc::ShapeList::from_vec(vec![rect]);
        }
        for from in group.pages {
            if let Some(page) = at.get(&from).and_then(|&i| doc.pages.get_mut(i)) {
                Arc::make_mut(page).back_page = Some(id);
            }
        }
    }
    Ok(())
}

/// The one rectangle of a colour's page: its size the page's (by formulas, so that it follows the page), the colour, no line, and not selected by a click.
fn colour_rectangle(b: &mut Builder, reading: &mut Reading<'_>, colour: &Colour, (w, h): (f64, f64)) -> Result<Arc<Shape>, DrawioError> {
    let mut sheet = Sheet { links: ROOT_LINKS, ..Sheet::default() };
    for (name, source, value) in [
        ("PinX", "ThePage!PageWidth*0.5", w * 0.5),
        ("PinY", "ThePage!PageHeight*0.5", h * 0.5),
        ("Width", "ThePage!PageWidth", w),
        ("Height", "ThePage!PageHeight", h),
        ("LocPinX", "Width*0.5", w * 0.5),
        ("LocPinY", "Height*0.5", h * 0.5),
    ] {
        let cell = b.forms().length(source, value)?;
        put(&mut sheet.cells, name, cell);
    }
    put(&mut sheet.cells, "FillPattern", plain(1.0));
    put(&mut sheet.cells, "FillForegnd", text(&colour.to_hex()));
    if colour.a != 255 {
        put(&mut sheet.cells, "FillForegndTrans", plain(super::fill::with_alpha(0.0, colour.a)));
    }
    put(&mut sheet.cells, "LinePattern", plain(0.0));
    put(&mut sheet.cells, "LockSelect", plain(1.0));
    sheet.sections.push(frame_box(b, (w, h), false)?);
    sheet.fit_string_units();
    let (bytes, items) = cost::sheet(&sheet);
    reading.charge(Unit::ModelItems, u64::try_from(items).unwrap_or(u64::MAX))?;
    b.tally.charge(bytes.saturating_add(cost::shape(0)))?;
    Ok(Arc::new(Shape { kind: ShapeType::Shape, sheet: Arc::new(sheet), ..Shape::new(1) }))
}
