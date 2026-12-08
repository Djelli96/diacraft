//! The Windows clipboard, through `clipboard-win`'s safe calls.
//!
//! Every format is made when the item is written (delayed rendering needs a null `SetClipboardData` and a window answering `WM_RENDERFORMAT`, which this crate
//! cannot do safely), and the system keeps the data after the program ends. Text is written as UTF-16 with CR LF lines (`CF_UNICODETEXT`, from which the system
//! makes `CF_TEXT` and `CF_OEMTEXT`), a bitmap as `CF_DIBV5` (from which the system makes `CF_DIB` and `CF_BITMAP`), an EMF as a handle to an enhanced
//! metafile (`CF_ENHMETAFILE`, from which the system makes `CF_METAFILEPICT`), every other format under its registered name. The handle is made from the
//! EMF's bytes by the fork's safe `raw::set_enh_metafile` and `raw::set_enh_metafile_with` (`SetEnhMetaFileBits`), which delete it when the clipboard does
//! not take it and leave it to the system when it does: the bytes never go under number 14 as a block of memory. The clipboard is emptied by the
//! first format that can be put (`backend::put_formats`), and by no other, so a copy of which nothing can be written leaves what was there. A registered format's block may be longer than the data put
//! in it: a reader of a format of a program's own finds the data's end itself. The standard formats read from another program besides (`CF_DIB`,
//! `CF_HDROP`) are blocks of memory too, read as their bytes are. A metafile handle (`CF_ENHMETAFILE`) is not: the bytes of the EMF it holds are copied by the
//! fork's safe `raw::get_enh_metafile` (`GetEnhMetaFileBits`), which reads no more than the cap and leaves the handle the system's. The change
//! count is the clipboard's sequence number.

use std::num::NonZeroU32;
use std::time::{Duration, Instant};

use clipboard_win::options::NoClear;
use clipboard_win::{formats, raw};

use crate::backend::{Board, make_all, put_formats};
use crate::text::{from_system, to_windows};
use crate::{Backend, Capabilities, ClipboardError, Format, Item, MAX_LISTED_FORMATS, Persistence, WindowsData, Written};

/// How long between two tries to open a clipboard another program holds open.
const HELD_OPEN_PAUSE: Duration = Duration::from_millis(10);

/// What the fork's `raw::get_enh_metafile` says of a metafile larger than the bytes it may read (`ERROR_INSUFFICIENT_BUFFER`).
const ERROR_INSUFFICIENT_BUFFER: i32 = 122;

/// A client of the Windows clipboard.
#[derive(Default)]
pub struct Windows {
    /// The clipboard's sequence number after our last write.
    written: Option<NonZeroU32>,
}

fn failed(why: clipboard_win::ErrorCode) -> ClipboardError {
    ClipboardError::Failed(format!("{why}"))
}

/// The clipboard opened, tried again while another program holds it open and until `deadline`: never without end. Dropping the guard closes it.
fn opened(deadline: Instant) -> Result<clipboard_win::Clipboard, ClipboardError> {
    loop {
        match clipboard_win::Clipboard::new() {
            Ok(guard) => return Ok(guard),
            Err(why) if Instant::now() >= deadline => {
                log::debug!("another program holds the clipboard open: {why}");
                return Err(ClipboardError::Timeout);
            }
            Err(_) => std::thread::sleep(HELD_OPEN_PAUSE),
        }
    }
}

/// The number of `format`: a standard format's own (`CF_UNICODETEXT`, `CF_DIBV5`), else the one registered under its name.
fn number(format: &Format) -> Result<u32, ClipboardError> {
    if let Some(standard) = format.windows_standard() {
        return Ok(standard);
    }
    match format.windows_name() {
        Some(name) => raw::register_format(name).map(NonZeroU32::get).ok_or_else(|| ClipboardError::Failed(format!("`{name}` cannot be registered"))),
        None => Err(ClipboardError::Unsupported("the format has no name on Windows".to_owned())),
    }
}

/// A name for a listed format: the registered name, or the number.
fn listed_name(id: u32) -> String {
    match id {
        formats::CF_UNICODETEXT => "CF_UNICODETEXT".to_owned(),
        formats::CF_TEXT => "CF_TEXT".to_owned(),
        formats::CF_BITMAP => "CF_BITMAP".to_owned(),
        formats::CF_DIB => "CF_DIB".to_owned(),
        formats::CF_DIBV5 => "CF_DIBV5".to_owned(),
        formats::CF_ENHMETAFILE => "CF_ENHMETAFILE".to_owned(),
        formats::CF_HDROP => "CF_HDROP".to_owned(),
        id => raw::format_name_big(id).unwrap_or_else(|| format!("format {id}")),
    }
}

/// The clipboard while it is open. Each of `clipboard-win`'s setters makes its memory block or its metafile handle first and empties the clipboard
/// only then, when it is the setter that empties.
struct Open;

impl Board for Open {
    fn put(&mut self, format: &Format, bytes: &[u8], empty: bool) -> Result<(), ClipboardError> {
        match format.windows_data() {
            WindowsData::Text => {
                let text = to_windows(std::str::from_utf8(bytes).map_err(|_| ClipboardError::NotText)?);
                if empty { raw::set_string(&text) } else { raw::set_string_with(&text, NoClear) }.map_err(failed)
            }
            // A handle the system makes from the bytes, and owns once it holds it: a refusal leaves the EMF out.
            WindowsData::EnhancedMetafile => {
                if empty { raw::set_enh_metafile(bytes) } else { raw::set_enh_metafile_with(bytes, NoClear) }.map_err(failed)
            }
            WindowsData::Memory => {
                let id = number(format)?;
                if empty { raw::set(id, bytes) } else { raw::set_without_clear(id, bytes) }.map_err(failed)
            }
        }
    }
}

/// The bytes of the enhanced metafile the open clipboard holds a handle to, at most `cap`: copied out of the handle, which stays the system's.
fn metafile(cap: usize) -> Result<Vec<u8>, ClipboardError> {
    let mut data = Vec::new();
    match raw::get_enh_metafile(&mut data, cap) {
        Ok(_) => Ok(data),
        Err(why) if why.raw_code() == ERROR_INSUFFICIENT_BUFFER => Err(ClipboardError::TooLarge { limit: cap }),
        Err(why) => Err(failed(why)),
    }
}

impl Backend for Windows {
    fn capabilities(&self) -> Capabilities {
        Capabilities { name: "Windows", late_render: false, persistence: Persistence::AfterExit }
    }

    fn write(&mut self, item: Item, deadline: Instant) -> Result<Written, ClipboardError> {
        // Made before the clipboard is opened, so that no program is kept waiting meanwhile.
        let (made, left_out) = make_all(item, deadline)?;
        let _open = opened(deadline)?;
        let written = put_formats(&mut Open, made, left_out);
        // Read while the clipboard is still open, so that another program's write cannot come between and be taken for ours. A write that put nothing
        // leaves what was there, and whose it was.
        if written.as_ref().is_ok_and(|written| !written.offered.is_empty()) {
            self.written = raw::seq_num();
        }
        written
    }

    fn formats(&mut self, deadline: Instant) -> Result<Vec<String>, ClipboardError> {
        let _open = opened(deadline)?;
        Ok(raw::EnumFormats::new().take(MAX_LISTED_FORMATS).map(listed_name).collect())
    }

    fn read(&mut self, format: &Format, cap: usize, deadline: Instant) -> Result<Option<Vec<u8>>, ClipboardError> {
        let id = number(format)?;
        let _open = opened(deadline)?;
        if !raw::is_format_avail(id) {
            return Ok(None);
        }
        if format.windows_data() == WindowsData::EnhancedMetafile {
            return metafile(cap).map(Some);
        }
        let size = raw::size(id).map_or(0, std::num::NonZeroUsize::get);
        // UTF-16 text is at most twice the bytes of its UTF-8, and has CR before each LF and a NUL: what is larger cannot fit.
        let most = if *format == Format::Text { cap.saturating_mul(4).saturating_add(4) } else { cap };
        if size > most {
            return Err(ClipboardError::TooLarge { limit: cap });
        }
        if size == 0 {
            return Ok(Some(Vec::new()));
        }
        let mut data = Vec::new();
        if *format == Format::Text {
            raw::get_string(&mut data).map_err(failed)?;
            data = from_system(&String::from_utf8_lossy(&data)).into_bytes();
        } else {
            raw::get_vec(id, &mut data).map_err(failed)?;
        }
        if data.len() > cap { Err(ClipboardError::TooLarge { limit: cap }) } else { Ok(Some(data)) }
    }

    fn owns(&mut self, _deadline: Instant) -> Result<bool, ClipboardError> {
        Ok(self.written.is_some() && raw::seq_num() == self.written)
    }

    fn change_count(&mut self) -> Option<u64> {
        raw::seq_num().map(|n| u64::from(n.get()))
    }
}
