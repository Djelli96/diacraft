//! The formats an item offers, and the name each system gives them.

use thiserror::Error;

/// The most bytes a name of a format of a program's own may have, on every system.
pub const MAX_NAME_BYTES: usize = 127;

/// The names plain text goes under on X11 and Wayland, best first.
pub const TEXT_MIME_NAMES: [&str; 5] = ["text/plain;charset=utf-8", "UTF8_STRING", "text/plain", "TEXT", "STRING"];

/// The MIME name of a PNG picture.
pub const PNG_MIME_NAME: &str = "image/png";

/// The MIME name of a list of files.
pub const FILE_LIST_MIME_NAME: &str = "text/uri-list";

/// The macOS pasteboard type of a file's URL.
pub const FILE_LIST_MAC_NAME: &str = "public.file-url";

/// The registered Windows format a PNG picture goes under.
pub const PNG_WINDOWS_NAME: &str = "PNG";

/// The numbers of the standard Windows formats an item can hold (Microsoft Learn, "Standard Clipboard Formats").
const CF_UNICODETEXT: u32 = 13;
const CF_DIBV5: u32 = 17;
const CF_DIB: u32 = 8;
const CF_HDROP: u32 = 15;
const CF_ENHMETAFILE: u32 = 14;

/// The macOS pasteboard types of text and of a PNG picture.
pub const TEXT_MAC_NAME: &str = "public.utf8-plain-text";
/// The macOS pasteboard type of a PNG picture.
pub const PNG_MAC_NAME: &str = "public.png";

/// Names the protocols use for their own ends: a format of a program's own may not take one.
const PROTOCOL_NAMES: [&str; 9] = ["TARGETS", "TIMESTAMP", "MULTIPLE", "SAVE_TARGETS", "INCR", "DELETE", "CLIPBOARD", "PRIMARY", "ATOM_PAIR"];

/// One format of an item.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Format {
    /// Plain text. It is held and given as UTF-8 with LF line ends; each system's own form (UTF-16 with CR LF and a NUL on Windows) is the backend's.
    Text,
    /// A PNG picture, as it is.
    Png,
    /// A Windows device-independent bitmap with a `BITMAPV5HEADER` (`CF_DIBV5`), the standard format 17 and no registered name. No other system has it.
    DibV5,
    /// A Windows device-independent bitmap (`CF_DIB`), the standard format 8: read from another program, never made by this one. No other system has it.
    Dib,
    /// An enhanced metafile, a vector picture (`CF_ENHMETAFILE`): the standard Windows format 14 and no registered name. The clipboard holds a handle the
    /// system makes from the bytes of an EMF file, not the bytes ([`WindowsData::EnhancedMetafile`]); a read gives the bytes of the EMF behind another program's
    /// handle. No other system has it.
    Emf,
    /// The files another program copied: Windows' `CF_HDROP` (the standard format 15, a `DROPFILES` block), the `text/uri-list` of X11 and Wayland, and the
    /// file URLs of the macOS pasteboard's items, one a line. Each system's bytes are its own: a reader decodes them by the system.
    FileList,
    /// A format of a program's own, under the name each system gives it.
    Custom(CustomFormat),
}

/// A format of a program's own: the name it has on Windows (a registered clipboard format), on macOS (a pasteboard type) and as a MIME type (X11, Wayland
/// and the browser's custom formats). The names are checked when it is made.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CustomFormat {
    windows: String,
    mac: String,
    mime: String,
}

/// Why a name of a format of a program's own is refused.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum NameError {
    #[error("a clipboard format name is empty")]
    Empty,
    #[error("a clipboard format name is longer than {MAX_NAME_BYTES} bytes")]
    TooLong,
    #[error("a clipboard format name holds the character {0:?}")]
    Character(char),
    #[error("a clipboard MIME name is not `type/subtype`")]
    NotMime,
    #[error("a clipboard format name belongs to the system or to a common format")]
    Reserved,
}

/// Checks the length and each character of a name against `allowed`.
fn check(name: &str, allowed: impl Fn(char) -> bool) -> Result<(), NameError> {
    if name.is_empty() {
        return Err(NameError::Empty);
    }
    if name.len() > MAX_NAME_BYTES {
        return Err(NameError::TooLong);
    }
    match name.chars().find(|c| !allowed(*c)) {
        Some(c) => Err(NameError::Character(c)),
        None => Ok(()),
    }
}

impl CustomFormat {
    /// A format with the names `windows` (printable ASCII; spaces inside are allowed, as in a registered format's name), `mac` (a uniform type
    /// identifier: ASCII letters, digits, `.`, `-` and `_`) and `mime` (`type/subtype`, printable ASCII with no space).
    pub fn new(windows: &str, mac: &str, mime: &str) -> Result<CustomFormat, NameError> {
        check(windows, |c| c == ' ' || c.is_ascii_graphic())?;
        check(mac, |c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))?;
        check(mime, |c| c.is_ascii_graphic())?;
        if windows.starts_with(' ') || windows.ends_with(' ') {
            return Err(NameError::Character(' '));
        }
        let essence = mime.split(';').next().unwrap_or_default();
        let mut parts = essence.split('/');
        match (parts.next(), parts.next(), parts.next()) {
            (Some(kind), Some(subtype), None) if !kind.is_empty() && !subtype.is_empty() => {}
            _ => return Err(NameError::NotMime),
        }
        // Windows registers names without regard to case.
        let windows_taken = windows.eq_ignore_ascii_case(PNG_WINDOWS_NAME);
        let mac_taken = mac == TEXT_MAC_NAME || mac == PNG_MAC_NAME || mac == FILE_LIST_MAC_NAME;
        let mime_taken = mime == PNG_MIME_NAME || mime == FILE_LIST_MIME_NAME || TEXT_MIME_NAMES.contains(&mime);
        let protocol = [windows, mac, mime].iter().any(|name| PROTOCOL_NAMES.contains(name));
        if windows_taken || mac_taken || mime_taken || protocol {
            return Err(NameError::Reserved);
        }
        Ok(CustomFormat { windows: windows.to_owned(), mac: mac.to_owned(), mime: mime.to_owned() })
    }

    /// The registered Windows format's name.
    pub fn windows(&self) -> &str {
        &self.windows
    }

    /// The macOS pasteboard type.
    pub fn mac(&self) -> &str {
        &self.mac
    }

    /// The MIME type.
    pub fn mime(&self) -> &str {
        &self.mime
    }
}

impl Format {
    /// The names the format goes under on X11 and Wayland, best first.
    pub fn mime_names(&self) -> Vec<&str> {
        match self {
            Format::Text => TEXT_MIME_NAMES.to_vec(),
            Format::Png => vec![PNG_MIME_NAME],
            Format::DibV5 | Format::Dib | Format::Emf => Vec::new(),
            Format::FileList => vec![FILE_LIST_MIME_NAME],
            Format::Custom(custom) => vec![custom.mime()],
        }
    }

    /// The registered Windows format's name; `None` for a standard format, which has a number of its own ([`Format::windows_standard`]).
    pub fn windows_name(&self) -> Option<&str> {
        match self {
            Format::Text | Format::DibV5 | Format::Dib | Format::Emf | Format::FileList => None,
            Format::Png => Some(PNG_WINDOWS_NAME),
            Format::Custom(custom) => Some(custom.windows()),
        }
    }

    /// The number of a standard Windows format: `CF_UNICODETEXT` (13) for text, `CF_DIBV5` (17) and `CF_DIB` (8) for the bitmaps, `CF_ENHMETAFILE` (14) for
    /// the metafile, `CF_HDROP` (15) for a list of files; `None` for a format registered by name.
    pub fn windows_standard(&self) -> Option<u32> {
        match self {
            Format::Text => Some(CF_UNICODETEXT),
            Format::DibV5 => Some(CF_DIBV5),
            Format::Dib => Some(CF_DIB),
            Format::Emf => Some(CF_ENHMETAFILE),
            Format::FileList => Some(CF_HDROP),
            Format::Png | Format::Custom(_) => None,
        }
    }

    /// The macOS pasteboard type; empty for a format macOS does not have.
    pub fn mac_name(&self) -> &str {
        match self {
            Format::Text => TEXT_MAC_NAME,
            Format::Png => PNG_MAC_NAME,
            Format::DibV5 | Format::Dib | Format::Emf => "",
            Format::FileList => FILE_LIST_MAC_NAME,
            Format::Custom(custom) => custom.mac(),
        }
    }

    /// How the Windows clipboard holds the format's data, and so which call puts it there.
    pub fn windows_data(&self) -> WindowsData {
        match self {
            Format::Text => WindowsData::Text,
            Format::Emf => WindowsData::EnhancedMetafile,
            Format::Png | Format::DibV5 | Format::Dib | Format::FileList | Format::Custom(_) => WindowsData::Memory,
        }
    }
}

/// How the Windows clipboard holds a format's data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowsData {
    /// UTF-16 text with CR LF lines and a NUL, put by the text call (`CF_UNICODETEXT`).
    Text,
    /// A handle to an enhanced metafile, which the system makes from the bytes of an EMF file and owns once it holds it: never the bytes in a block of memory.
    EnhancedMetafile,
    /// The bytes as they are, in a block of global memory.
    Memory,
}
