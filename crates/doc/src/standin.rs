//! The pictures a drawing holds that are not drawn from their own bytes, SVG and WebP, and the PNG that stands in for one
//! (owner ruling of 2026-12-04).
//!
//! * **Which bytes** ([`Original`]): judged by the bytes. A WebP is a RIFF file with `WEBP` at bytes 8 to 11; an SVG is text whose root element
//!   is `svg` in the SVG namespace (or in none, which DiaCraft's SVG reader takes too).
//! * **The stand-in** ([`StandIns`]): the PNG that is shown, and written beside the original in `.odg` and VSDX files. A cache beside the pictures
//!   and never content: two documents are equal whatever it holds, and no format of DiaCraft's own stores it (the engine draws it again).

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::Arc;

use crate::shape::Media;

/// The SVG namespace.
const SVG_NS: &str = "http://www.w3.org/2000/svg";

/// The most bytes of a text looked through for its root element.
const ROOT_HEAD_BYTES: usize = 64 * 1024;

/// The most attributes of a root element looked through for its namespace.
const ROOT_ATTRS: usize = 256;

/// The pixels to the inch of a drawn stand-in.
pub const STAND_IN_PPI: f64 = 150.0;

/// The longest side of a drawn stand-in, in pixels.
pub const STAND_IN_MAX_SIDE: u32 = 4096;

/// The most stand-ins one document keeps, and the most bytes their PNGs have between them.
const MAX_STAND_INS: usize = 65_536;
const MAX_STAND_IN_BYTES: u64 = 512 * 1024 * 1024;

/// A kind of picture that a PNG stands in for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Original {
    Svg,
    Webp,
}

impl Original {
    /// The media type.
    pub fn media_type(self) -> &'static str {
        match self {
            Original::Svg => "image/svg+xml",
            Original::Webp => "image/webp",
        }
    }

    /// The extension of a file or a part of this kind.
    pub fn extension(self) -> &'static str {
        match self {
            Original::Svg => "svg",
            Original::Webp => "webp",
        }
    }

    /// What the bytes alone say.
    pub fn of_bytes(bytes: &[u8]) -> Option<Original> {
        if is_webp(bytes) {
            Some(Original::Webp)
        } else if is_svg(bytes) {
            Some(Original::Svg)
        } else {
            None
        }
    }

    /// What a picture is: by its bytes, or an SVG by the type it was given when its bytes are text of XML (an SVG whose root is not `svg` is
    /// still one a person was told they have: it is carried, and a placeholder stands in for it). Bytes of another picture format are that
    /// format whatever type is claimed.
    pub fn of_media(media: &Media) -> Option<Original> {
        Original::of_bytes(&media.bytes).or_else(|| {
            let claimed = media.content_type.split(';').next().unwrap_or_default().trim();
            (claimed.eq_ignore_ascii_case(Original::Svg.media_type()) && looks_like_xml(&media.bytes)).then_some(Original::Svg)
        })
    }
}

/// Whether the bytes begin a RIFF file of the form `WEBP`.
pub fn is_webp(bytes: &[u8]) -> bool {
    bytes.get(..4) == Some(b"RIFF".as_slice()) && bytes.get(8..12) == Some(b"WEBP".as_slice())
}

/// Whether the bytes are text whose root element is `svg` in the SVG namespace, or `svg` with no prefix and no namespace.
pub fn is_svg(bytes: &[u8]) -> bool {
    head(bytes).is_some_and(|text| root_is_svg(&text))
}

/// Whether the bytes could be XML text: after a byte order mark and white space, `<`.
fn looks_like_xml(bytes: &[u8]) -> bool {
    head(bytes).is_some_and(|text| text.trim_ascii_start().first() == Some(&b'<'))
}

/// The head of the bytes as UTF-8 text's bytes: as they are, or made of UTF-16 when they begin with its byte order mark. Bytes that are not XML
/// at all (a first byte other than white space and `<`) are told by that byte alone, so a walk over many pictures costs them nothing.
fn head(bytes: &[u8]) -> Option<Cow<'_, [u8]>> {
    let head = bytes.get(..bytes.len().min(ROOT_HEAD_BYTES))?;
    let utf16 = |big: bool, body: &[u8]| {
        let units = body.as_chunks::<2>().0.iter().map(|&pair| if big { u16::from_be_bytes(pair) } else { u16::from_le_bytes(pair) });
        char::decode_utf16(units).map_while(Result::ok).collect::<String>().into_bytes()
    };
    match head {
        [0xFF, 0xFE, body @ ..] => Some(Cow::Owned(utf16(false, body))),
        [0xFE, 0xFF, body @ ..] => Some(Cow::Owned(utf16(true, body))),
        _ => {
            let body = head.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(head);
            (body.trim_ascii_start().first() == Some(&b'<')).then_some(Cow::Borrowed(body))
        }
    }
}

/// Where `needle` first stands in `hay`.
fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

/// Whether the root element of the XML text `text` is SVG's. The walk is linear: each round passes what it looked through.
fn root_is_svg(mut text: &[u8]) -> bool {
    // What may stand before the root: white space, the declaration, instructions, comments and a document type.
    loop {
        text = text.trim_ascii_start();
        let end: &[u8] = if text.starts_with(b"<?") {
            b"?>"
        } else if text.starts_with(b"<!--") {
            b"-->"
        } else if text.starts_with(b"<!") {
            // A document type with declarations of its own ends at the bracket that closes them.
            match text.iter().position(|&b| b == b'[' || b == b'>') {
                Some(at) if text.get(at) == Some(&b'[') => b"]>",
                Some(_) => b">",
                None => return false,
            }
        } else {
            break;
        };
        let Some(at) = find(text, end) else { return false };
        let Some(rest) = text.get(at.saturating_add(end.len())..) else { return false };
        text = rest;
    }
    let Some(tag) = text.strip_prefix(b"<") else { return false };
    let space_or_end = |b: &u8| b.is_ascii_whitespace() || *b == b'>' || *b == b'/';
    let at = tag.iter().position(space_or_end).unwrap_or(tag.len());
    let Some((name, mut rest)) = tag.split_at_checked(at) else { return false };
    let colon = name.iter().position(|&b| b == b':');
    let (prefix, local) = match colon {
        Some(at) => (name.get(..at).unwrap_or_default(), name.get(at.saturating_add(1)..).unwrap_or_default()),
        None => (&[][..], name),
    };
    if local != b"svg" || rest.is_empty() {
        return false;
    }
    let declaration = if prefix.is_empty() { b"xmlns".to_vec() } else { [b"xmlns:", prefix].concat() };
    for _ in 0..ROOT_ATTRS {
        rest = rest.trim_ascii_start();
        if matches!(rest.first(), None | Some(b'>' | b'/')) {
            break;
        }
        let Some(eq) = rest.iter().position(|&b| b == b'=') else { return false };
        let (attr, after) =
            (rest.get(..eq).unwrap_or_default().trim_ascii_end(), rest.get(eq.saturating_add(1)..).unwrap_or_default().trim_ascii_start());
        let Some((&quote, value)) = after.split_first().filter(|(q, _)| matches!(q, b'"' | b'\'')) else { return false };
        let Some(close) = value.iter().position(|&b| b == quote) else { return false };
        if attr == declaration.as_slice() {
            let value = value.get(..close);
            return value == Some(SVG_NS.as_bytes()) || (prefix.is_empty() && value == Some(b"".as_slice()));
        }
        rest = value.get(close.saturating_add(1)..).unwrap_or_default();
    }
    // No declaration: a root with no prefix is read as SVG, a prefixed one names no namespace.
    prefix.is_empty()
}

/// The size in pixels of the stand-in of a frame `width` by `height` inches on paper: [`STAND_IN_PPI`] pixels to the inch, the longer side at most
/// [`STAND_IN_MAX_SIDE`] and each side at least 1.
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

#[derive(Clone, Debug)]
struct Entry {
    /// Held so that its address is no other picture's while the entry exists.
    original: Arc<Media>,
    png: Arc<Media>,
    from_file: bool,
}

/// The stand-ins of a document, by the picture each stands for.
#[derive(Clone, Debug, Default)]
pub struct StandIns(Option<Arc<Held>>);

#[derive(Clone, Debug, Default)]
struct Held {
    entries: HashMap<usize, Entry>,
    /// The bytes of the PNGs.
    bytes: u64,
}

impl StandIns {
    fn entry(&self, original: &Arc<Media>) -> Option<&Entry> {
        self.0.as_ref()?.entries.get(&Arc::as_ptr(original).addr()).filter(|e| Arc::ptr_eq(&e.original, original))
    }

    /// The PNG that stands for `original`.
    pub fn png(&self, original: &Arc<Media>) -> Option<&Arc<Media>> {
        self.entry(original).map(|e| &e.png)
    }

    /// Whether the PNG of `original` is the one a file held, which a save writes again as it is.
    pub fn from_file(&self, original: &Arc<Media>) -> bool {
        self.entry(original).is_some_and(|e| e.from_file)
    }

    /// Keeps `png` as the stand-in of `original`: `from_file` when a file held it. Past 65,536 pictures or 512 MiB of PNGs nothing more is kept.
    pub fn insert(&mut self, original: Arc<Media>, png: Arc<Media>, from_file: bool) {
        self.insert_within(original, png, from_file, (MAX_STAND_INS, MAX_STAND_IN_BYTES));
    }

    fn insert_within(&mut self, original: Arc<Media>, png: Arc<Media>, from_file: bool, (most, most_bytes): (usize, u64)) {
        let held = Arc::make_mut(self.0.get_or_insert_with(Arc::default));
        let key = Arc::as_ptr(&original).addr();
        let replaced = held.entries.get(&key).map_or(0, |e| e.png.bytes.len() as u64);
        let bytes = held.bytes.saturating_sub(replaced).saturating_add(png.bytes.len() as u64);
        if (held.entries.len() < most || held.entries.contains_key(&key)) && bytes <= most_bytes {
            held.entries.insert(key, Entry { original, png, from_file });
            held.bytes = bytes;
        }
    }

    pub fn is_empty(&self) -> bool {
        self.0.as_ref().is_none_or(|h| h.entries.is_empty())
    }

    /// The bytes of the PNGs held.
    pub fn bytes(&self) -> u64 {
        self.0.as_ref().map_or(0, |h| h.bytes)
    }

    /// An address that two clones of one cache share, for a count that takes each once.
    pub fn address(&self) -> Option<usize> {
        self.0.as_ref().map(|h| Arc::as_ptr(h).addr())
    }
}

/// A cache is not content: every two are equal.
impl PartialEq for StandIns {
    fn eq(&self, _: &StandIns) -> bool {
        true
    }
}

impl Eq for StandIns {}

#[cfg(test)]
mod tests {
    use super::*;

    fn media(content_type: &str, bytes: &[u8]) -> Arc<Media> {
        Arc::new(Media { part: Arc::from("p"), content_type: Arc::from(content_type), bytes: Arc::from(bytes) })
    }

    #[test]
    fn a_webp_is_a_riff_of_the_webp_form() {
        assert!(is_webp(b"RIFF\x16\0\0\0WEBPVP8X"));
        for none in [&b""[..], b"RIFF", b"RIFF\0\0\0\0WAVE", b"riff\0\0\0\0WEBP", b"RIFF\0\0\0\0WEB"] {
            assert!(!is_webp(none), "{none:?}");
        }
    }

    #[test]
    fn an_svg_is_a_root_element_svg_in_svgs_namespace_or_in_none() {
        let svg = [
            r#"<svg xmlns="http://www.w3.org/2000/svg"/>"#,
            r#"<svg xmlns="">"#,
            "<svg></svg>",
            "<svg\n width='1'/>",
            "\u{feff}<?xml version=\"1.0\"?>\n<!-- a > b --><!DOCTYPE svg PUBLIC \"-//W3C//DTD SVG 1.1//EN\" \"x.dtd\">\n<svg xmlns=\"http://www.w3.org/2000/svg\">",
            "<!DOCTYPE svg [<!ENTITY a \"b\">]><svg>",
            r#"<s:svg xmlns:s="http://www.w3.org/2000/svg">"#,
            r#"<svg a="b>c" xmlns="http://www.w3.org/2000/svg">"#,
        ];
        for text in svg {
            assert!(is_svg(text.as_bytes()), "{text}");
        }
        let other = [
            "",
            "svg",
            "<svg",
            "<svgx>",
            "<picture>",
            "<html><svg/></html>",
            r#"<svg xmlns="urn:other"/>"#,
            r#"<x:svg/>"#,
            r#"<x:svg xmlns:x="urn:other"/>"#,
            "<!-- <svg> -->",
            "<svg a=b>",
        ];
        for text in other {
            assert!(!is_svg(text.as_bytes()), "{text}");
        }
        // UTF-16 with its byte order mark, and a head cut inside a character.
        let utf16: Vec<u8> = [0xFF, 0xFE].into_iter().chain("<svg/>".encode_utf16().flat_map(u16::to_le_bytes)).collect();
        assert!(is_svg(&utf16));
        let mut long = b"<svg/>".to_vec();
        long.extend_from_slice("é".repeat(ROOT_HEAD_BYTES).as_bytes());
        assert!(is_svg(&long));
        // Many declarations before the root are passed in one walk.
        let mut many = b"<!a>".repeat(ROOT_HEAD_BYTES / 8);
        many.extend_from_slice(b"<svg/>");
        assert!(is_svg(&many));
        // What stands before the root is looked through only within the head.
        let mut late = vec![b' '; ROOT_HEAD_BYTES];
        late.extend_from_slice(b"<svg/>");
        assert!(!is_svg(&late));
    }

    #[test]
    fn a_claimed_type_makes_an_svg_of_xml_text_and_nothing_else() {
        let kind = |t: &str, b: &[u8]| Original::of_media(&media(t, b));
        assert_eq!(kind("image/svg+xml", b"<picture/>"), Some(Original::Svg));
        assert_eq!(kind("IMAGE/SVG+XML; charset=utf-8", b"  <a/>"), Some(Original::Svg));
        assert_eq!(kind("image/svg+xml", b"nothing"), None);
        assert_eq!(kind("image/png", b"<picture/>"), None);
        assert_eq!(kind("image/svg+xml", &[0x89, b'P', b'N', b'G']), None);
        assert_eq!(kind("image/png", b"RIFF\0\0\0\0WEBP"), Some(Original::Webp));
    }

    #[test]
    fn a_stand_in_is_150_pixels_to_the_inch_the_longer_side_at_most_4096_and_each_at_least_1() {
        assert_eq!(stand_in_pixels(2.0, 1.0), (300, 150));
        assert_eq!(stand_in_pixels(100.0, 50.0), (4096, 2048));
        assert_eq!(stand_in_pixels(1.0, 1000.0), (4, 4096));
        assert_eq!(stand_in_pixels(0.0, 0.001), (1, 1));
        assert_eq!(stand_in_pixels(-2.0, f64::NAN), (300, 1));
        assert_eq!(stand_in_pixels(f64::INFINITY, 1.0), (1, 150));
    }

    #[test]
    fn a_stand_in_is_found_by_its_own_picture_and_is_no_content() {
        let (a, b) = (media("image/svg+xml", b"<svg/>"), media("image/svg+xml", b"<svg/>"));
        let png = media("image/png", b"png");
        let mut held = StandIns::default();
        assert!(held.is_empty());
        held.insert(Arc::clone(&a), Arc::clone(&png), true);
        assert_eq!(held.png(&a).map(|m| &m.bytes), Some(&png.bytes));
        assert!(held.from_file(&a));
        assert_eq!(held.png(&b), None, "another allocation of the same bytes is another picture");
        assert_eq!(held, StandIns::default(), "a cache is not content");
        assert_eq!((held.bytes(), StandIns::default().bytes(), StandIns::default().address()), (3, 0, None));
        assert_eq!(held.clone().address(), held.address());
        // A replaced PNG counts once, and one past the bytes or the entries is not kept.
        held.insert_within(Arc::clone(&a), media("image/png", b"pngs"), false, (1, 4));
        assert_eq!((held.bytes(), held.from_file(&a)), (4, false));
        held.insert_within(Arc::clone(&b), media("image/png", b""), false, (1, 4));
        assert_eq!(held.png(&b), None, "no room for another entry");
        held.insert_within(Arc::clone(&a), media("image/png", b"pngs!"), false, (1, 4));
        assert_eq!(held.png(&a).map(|m| m.bytes.len()), Some(4), "no room for more bytes");
    }
}
