//! The DiaCraft desktop app, as a library so its parts can be tested without a window.
//!
//! - [`args`]: the command line and the environment variables the app reads.
//! - [`control_server`]: the loopback JSON-lines server that hands requests to the window.
//! - [`dialogs`]: the native Open dialog, and the message box of a start that failed.
//! - [`failure`]: what DiaCraft tells the person when it cannot start (a message box where nothing else would show it, standard error and the log).
//! - [`fallback`]: the graphics tries a start goes through before it gives up (DirectX 12 alone, the software adapter, OpenGL alone).
//! - [`graphics`]: which graphics adapter draws the window on macOS and Windows, checked to run commands before the window uses it.
//! - [`logging`]: the logger, with its rotating, size-limited log file.
//! - [`open_link`]: the desktop's opening of a web or mail address: `url` reads it, then `webbrowser` starts the system's browser (on Linux, with the click's activation token, through a helper).
//! - [`marker`]: what a start remembers about graphics tests that never returned (a driver that crashes or blocks), so that the next start leaves that adapter out.
//! - [`printing`]: the system's printers and the jobs sent to them, over `craft-print`.
//! - [`sentinel`]: the mark a start leaves until its window is ready, and the report of an earlier start that crashed or hung before that.
//! - [`startup`]: the one font database and the first drawing, before any command.
//! - [`system_clipboard`]: the window's system clipboard, over `diacraft-clipboard`.
//!
//! `main.rs` wires them to `eframe`: it starts the logger, reads the command line, starts the control
//! server if asked, and opens the window of `diacraft-ui-egui`.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

pub mod args;
pub mod control_server;
pub mod dialogs;
pub mod failure;
pub mod fallback;
pub mod graphics;
pub mod logging;
pub mod marker;
pub mod open_link;
pub mod printing;
pub mod sentinel;
pub mod startup;
#[cfg(not(target_arch = "wasm32"))]
pub mod system_bin;
pub mod system_clipboard;
