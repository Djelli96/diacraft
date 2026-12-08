//! A picture's address as a draw.io style holds it (S-W5; M-OUT-IMAGE), within the budgets of the file's reader.

use std::collections::HashMap;
use std::sync::Arc;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use diacraft_doc::Media;
use diacraft_mxfile::write::encode_component;

/// The most bytes one attribute holds (W-R12), and what is left of it for the other keys of the style that holds the picture.
const MAX_ATTRIBUTE: usize = 32 * 1024 * 1024;
const ROOM: usize = 4 * 1024;

/// The pictures of one write: each distinct one is encoded once, and all of them together are held to `total` bytes.
pub(super) struct Pictures<'d> {
    total: usize,
    used: usize,
    made: HashMap<(&'d str, &'d [u8]), Option<Arc<str>>>,
}

impl<'d> Pictures<'d> {
    /// Pictures that together hold at most `total` bytes of addresses.
    pub(super) fn new(total: usize) -> Pictures<'d> {
        Pictures { total, used: 0, made: HashMap::new() }
    }

    /// The address of `media`, counted against the budget, or `None` for a picture of a kind the file does not hold, too large for one attribute, or past the budget.
    pub(super) fn address(&mut self, media: &'d Media) -> Option<Arc<str>> {
        let key = (&*media.content_type, &*media.bytes);
        let made = self.made.entry(key).or_insert_with(|| address(&media.content_type, &media.bytes).map(Arc::from)).clone()?;
        let used = self.used.saturating_add(made.len());
        if used > self.total {
            return None;
        }
        self.used = used;
        Some(made)
    }
}

/// S-R35's short data address of a picture of `content_type`, when it is a kind the file holds and fits one attribute: PNG, JPEG, GIF, BMP and WebP in Base64, and SVG
/// percent-encoded (S-W5). SVG whose bytes are not UTF-8 gives none.
pub(super) fn address(content_type: &str, bytes: &[u8]) -> Option<String> {
    let kind = match content_type.to_ascii_lowercase().as_str() {
        "image/png" => "image/png",
        "image/jpeg" | "image/jpg" => "image/jpeg",
        "image/gif" => "image/gif",
        "image/bmp" | "image/x-ms-bmp" => "image/bmp",
        "image/webp" => "image/webp",
        "image/svg+xml" => "image/svg+xml",
        _ => return None,
    };
    let most = MAX_ATTRIBUTE - ROOM;
    if kind == "image/svg+xml" {
        let text = std::str::from_utf8(bytes).ok()?;
        let data = encode_component(text, most).ok()?;
        return Some(format!("data:{kind},{data}"));
    }
    let size = bytes.len().div_ceil(3).saturating_mul(4).saturating_add(kind.len()).saturating_add(6);
    (size <= most).then(|| format!("data:{kind},{}", STANDARD.encode(bytes)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn media(content_type: &str, bytes: &[u8]) -> Media {
        Media { part: Arc::from("p"), content_type: Arc::from(content_type), bytes: Arc::from(bytes) }
    }

    #[test]
    fn pictures_of_the_kinds_a_diagram_shows_have_an_address_and_others_none() {
        assert_eq!(address("image/png", b"\x89PNG").as_deref(), Some("data:image/png,iVBORw=="));
        assert_eq!(address("image/x-ms-bmp", b"BM").as_deref(), Some("data:image/bmp,Qk0="));
        assert_eq!(address("image/webp", b"RIFF").as_deref(), Some("data:image/webp,UklGRg=="));
        let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" width="1" height="1"/>"#;
        assert_eq!(
            address("image/svg+xml", svg).as_deref(),
            Some("data:image/svg+xml,%3Csvg%20xmlns%3D%22http%3A%2F%2Fwww.w3.org%2F2000%2Fsvg%22%20width%3D%221%22%20height%3D%221%22%2F%3E")
        );
        assert_eq!(address("image/svg+xml", b"\xff\xfe"), None);
        for other in ["image/x-emf", "image/x-wmf", "image/tiff", "application/octet-stream"] {
            assert_eq!(address(other, b"x"), None, "{other}");
        }
    }

    #[test]
    fn each_picture_is_encoded_once_and_all_are_held_to_the_budget() {
        let one = media("image/png", b"\x89PNG");
        let two = media("image/png", b"\x89PNG");
        let each = address("image/png", b"\x89PNG").map(|a| a.len()).unwrap_or(0);
        let mut pictures = Pictures::new(each * 2);
        let first = pictures.address(&one).unwrap();
        let again = pictures.address(&two).unwrap();
        assert!(Arc::ptr_eq(&first, &again), "one picture, one encoding");
        assert_eq!(pictures.address(&one), None, "a third use passes the budget");
    }
}
