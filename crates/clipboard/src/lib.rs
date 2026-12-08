//! The system clipboard for a desktop program.
//!
//! A copy is one [`Item`]: the same content in several formats, best first, each given as bytes or promised and made when it is asked for. A [`Service`] puts it on the
//! system's clipboard from a thread of its own, reads one format of what is there with a cap on its bytes, and bounds every wait, so that a window never hangs on
//! another program or on a display server. Each system's client is a [`Backend`], so a test puts one of its own in its place.
//!
//! | System | Client | Several formats | Made on request | Kept after the program ends |
//! |---|---|---|---|---|
//! | Windows | `clipboard-win` (safe calls) | yes | no: made at the write | yes |
//! | macOS | the pasteboard through `objc2-app-kit` (safe calls) | yes | no | yes |
//! | X11 | our own selection owner over `x11rb`, with `INCR` | yes | yes | only if a clipboard manager takes it |
//! | Wayland with data-control | `wl-clipboard-rs` | yes | no | no |
//! | Wayland without it (GNOME) | none: [`ClipboardError::Unavailable`] | | | |
//!
//! Late rendering on Windows needs a null `SetClipboardData` and a window that answers `WM_RENDERFORMAT`, and macOS promises need a class that implements a data
//! provider: both need `unsafe` code or a change to a dependency, which this crate does not do. GNOME's compositor has no data-control protocol: several formats
//! there need the window's own connection, which is the window toolkit's.
//!
//! **Pasted data is another program's.** A read refuses more than its cap before it holds it, where the system tells the size; every wait has a deadline; and a format
//! that is not offered is simply not there.
//!
//! The crate names no app and depends on no workspace crate, so that it can move to craft-libs.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

mod backend;
mod error;
pub mod filelist;
mod format;
mod item;
#[cfg(target_os = "macos")]
mod mac;
#[cfg(all(unix, not(any(target_os = "macos", target_os = "ios", target_os = "android", target_os = "emscripten"))))]
pub mod pipe;
mod service;
pub mod system;
pub mod text;
#[cfg(all(unix, not(any(target_os = "macos", target_os = "ios", target_os = "android", target_os = "emscripten"))))]
mod wayland;
pub mod webmap;
#[cfg(windows)]
mod windows;
pub mod x11;

pub use backend::{Backend, Capabilities, Persistence, Waker, Written};
pub use error::ClipboardError;
pub use format::{
    CustomFormat, FILE_LIST_MAC_NAME, FILE_LIST_MIME_NAME, Format, MAX_NAME_BYTES, NameError, PNG_MAC_NAME, PNG_MIME_NAME, PNG_WINDOWS_NAME,
    TEXT_MAC_NAME, TEXT_MIME_NAMES, WindowsData,
};
pub use item::{Item, ItemError, MAX_ITEM_BYTES, MAX_OFFER_BYTES, MAX_OFFERS, RenderBudget, Renderer};
pub use service::{CLOSE_WAIT, MAX_PENDING, Opener, Pending, Service, WRITE_BUDGET};

/// The most formats a listing of the clipboard gives.
pub const MAX_LISTED_FORMATS: usize = 256;
