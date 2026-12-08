//! Which system clipboard this program uses.
//!
//! On Linux and the other Unix desktops it follows the window system the window uses (winit's own order): a Wayland session unless `WINIT_UNIX_BACKEND` says
//! `x11`, else X11. A Wayland compositor without data-control gets no client and not the X server of XWayland: the window's own clipboard holds the selection
//! there, and a second owner would take it from it.

use std::ffi::OsString;

use crate::{Backend, ClipboardError};

/// The clipboard a program on a Unix desktop talks to, from its environment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    /// The Wayland compositor's data-control protocol.
    Wayland,
    /// The X server's selections.
    X11,
    /// Neither: no display.
    Nothing,
}

/// The clipboard for a program whose environment answers `var`, chosen as winit chooses its window system.
pub fn choose(var: impl Fn(&str) -> Option<OsString>) -> Choice {
    let set = |name: &str| var(name).is_some_and(|v| !v.is_empty());
    let x11_asked = var("WINIT_UNIX_BACKEND").is_some_and(|v| v == "x11");
    if !x11_asked && (set("WAYLAND_DISPLAY") || set("WAYLAND_SOCKET")) {
        Choice::Wayland
    } else if set("DISPLAY") {
        Choice::X11
    } else {
        Choice::Nothing
    }
}

/// A client of this machine's clipboard.
#[cfg(windows)]
pub fn open() -> Result<Box<dyn Backend>, ClipboardError> {
    Ok(Box::new(crate::windows::Windows::default()))
}

/// A client of this machine's clipboard.
#[cfg(target_os = "macos")]
pub fn open() -> Result<Box<dyn Backend>, ClipboardError> {
    Ok(Box::new(crate::mac::Mac::default()))
}

/// A client of this machine's clipboard.
#[cfg(all(unix, not(any(target_os = "macos", target_os = "ios", target_os = "android", target_os = "emscripten"))))]
pub fn open() -> Result<Box<dyn Backend>, ClipboardError> {
    match choose(|name| std::env::var_os(name)) {
        Choice::Wayland => Ok(Box::new(crate::wayland::Wayland::open()?)),
        Choice::X11 => Ok(Box::new(crate::x11::open()?)),
        Choice::Nothing => Err(ClipboardError::Unavailable("no display: neither WAYLAND_DISPLAY nor DISPLAY is set".to_owned())),
    }
}

/// A client of this machine's clipboard.
#[cfg(not(any(windows, target_os = "macos", all(unix, not(any(target_os = "ios", target_os = "android", target_os = "emscripten"))))))]
pub fn open() -> Result<Box<dyn Backend>, ClipboardError> {
    Err(ClipboardError::Unavailable("this system has no clipboard client here".to_owned()))
}
