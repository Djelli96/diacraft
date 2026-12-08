//! The browser's web custom formats on a system clipboard (the Clipboard API's "web " types, W3C): a custom format is written under a numbered name of the
//! system's, with a JSON map from its MIME type to that name, so that a page and a desktop program exchange it. On Windows the map is `Web Custom Format Map` and
//! the data `Web Custom Format0`, `1`, and so on; on macOS `org.w3.web-custom-format.map` and `org.w3.web-custom-format.type-0`; on X11 and Wayland
//! `application/web;type="custom/formatmap"` and `application/web;type="custom/format0"`. An item holds at most [`MAX_FORMATS`] of them.
//!
//! **A map is another program's.** It is read within [`MAX_MAP_BYTES`], must be a JSON object of strings, and gives only the numbered names of the three systems: it
//! can name no other format to read.

use std::collections::BTreeMap;

use crate::{CustomFormat, Format};

/// The most bytes of a map that are read.
pub const MAX_MAP_BYTES: usize = 64 * 1024;
/// The most custom formats one item holds: the numbers are below this.
pub const MAX_FORMATS: usize = 100;

/// The names the three systems give the map.
const MAP_NAMES: [&str; 3] = ["Web Custom Format Map", "org.w3.web-custom-format.map", "application/web;type=\"custom/formatmap\""];
/// What stands before and after the number in the names the three systems give the data.
const DATA_NAMES: [(&str, &str); 3] =
    [("Web Custom Format", ""), ("org.w3.web-custom-format.type-", ""), ("application/web;type=\"custom/format", "\"")];

/// Which system's names a map gives its data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    Windows,
    Mac,
    Unix,
}

impl Platform {
    /// The system this program runs on.
    pub fn current() -> Platform {
        if cfg!(windows) {
            Platform::Windows
        } else if cfg!(target_os = "macos") {
            Platform::Mac
        } else {
            Platform::Unix
        }
    }

    fn index(self) -> usize {
        match self {
            Platform::Windows => 0,
            Platform::Mac => 1,
            Platform::Unix => 2,
        }
    }

    /// The name the data numbered `n` has on this system.
    fn data_name(self, n: usize) -> Option<String> {
        DATA_NAMES.get(self.index()).map(|(before, after)| format!("{before}{n}{after}"))
    }
}

/// The map's format.
pub fn map_format() -> Option<Format> {
    let [windows, mac, mime] = MAP_NAMES;
    CustomFormat::new(windows, mac, mime).ok().map(Format::Custom)
}

/// The format of the data numbered `n`; `None` for a number past the limit.
pub fn data_format(n: usize) -> Option<Format> {
    if n >= MAX_FORMATS {
        return None;
    }
    let windows = Platform::Windows.data_name(n)?;
    let mac = Platform::Mac.data_name(n)?;
    let mime = Platform::Unix.data_name(n)?;
    CustomFormat::new(&windows, &mac, &mime).ok().map(Format::Custom)
}

/// A map that gives the custom format of MIME type `mime` the data numbered `n`, by `platform`'s name.
pub fn write(mime: &str, n: usize, platform: Platform) -> Vec<u8> {
    if n >= MAX_FORMATS {
        return Vec::new();
    }
    let Some(name) = platform.data_name(n) else { return Vec::new() };
    // A map of two strings always serialises.
    serde_json::to_vec(&BTreeMap::from([(mime, name)])).unwrap_or_default()
}

/// The number of the data the map gives the custom format of MIME type `mime`: `None` for a map past [`MAX_MAP_BYTES`], one that is not a JSON object of strings,
/// one without the type, and a value that is not one of the numbered names. NUL bytes after the object (the padding a Windows block may carry) are not part of
/// it.
pub fn find(map: &[u8], mime: &str) -> Option<usize> {
    if map.len() > MAX_MAP_BYTES {
        return None;
    }
    let end = map.iter().rposition(|b| *b != 0)?;
    let held: BTreeMap<String, String> = serde_json::from_slice(map.get(..=end)?).ok()?;
    let name = held.get(mime)?;
    let digits = DATA_NAMES.iter().find_map(|(before, after)| name.strip_prefix(before)?.strip_suffix(after))?;
    let plain = !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) && (digits == "0" || !digits.starts_with('0'));
    digits.parse::<usize>().ok().filter(|n| plain && *n < MAX_FORMATS)
}
