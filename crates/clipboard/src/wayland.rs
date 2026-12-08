//! The Wayland clipboard through the data-control protocol (`ext-data-control` or `wlr-data-control`), over `wl-clipboard-rs`.
//!
//! The data is taken when the item is written (every format is made then), and a thread of its own gives it to pasters until another program takes the
//! clipboard; it is gone when the program ends. The compositor decides the order it lists the formats in (the crate offers them in no order). GNOME's compositor
//! has no data-control protocol, so there is no client there.

use std::fs::File;
use std::os::fd::OwnedFd;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, mpsc};
use std::time::Instant;

use wl_clipboard_rs::copy::{MimeSource, MimeType as CopyType, Options, Source};
use wl_clipboard_rs::paste::{self, ClipboardType, MimeType as PasteType, Seat};

use crate::pipe::read_capped;
use crate::service::OPEN_BUDGET;
use crate::text::{from_latin1, from_system};
use crate::{
    Backend, Capabilities, ClipboardError, Format, Item, MAX_LISTED_FORMATS, Persistence, Written,
    backend::{make_all, only_named},
};

#[cfg(test)]
mod tests;

/// What a read asks of the compositor, so that a test puts one that never answers in its place.
trait Compositor: Send + Sync {
    /// The names the clipboard lists.
    fn mime_types(&self) -> Result<Vec<String>, paste::Error>;
    /// The reading end of the pipe the owner of the clipboard writes `mime` into.
    fn contents(&self, mime: &str) -> Result<OwnedFd, paste::Error>;
}

/// The compositor of the session.
struct Session;

impl Compositor for Session {
    fn mime_types(&self) -> Result<Vec<String>, paste::Error> {
        paste::get_mime_types_ordered(ClipboardType::Regular, Seat::Unspecified)
    }

    fn contents(&self, mime: &str) -> Result<OwnedFd, paste::Error> {
        paste::get_contents(ClipboardType::Regular, Seat::Unspecified, PasteType::Specific(mime)).map(|(pipe, _)| OwnedFd::from(pipe))
    }
}

/// The reads' round trips to the compositor, each made on a thread of its own so that the wait for it ends by the deadline: the library has no time limit,
/// and a compositor that stops answering keeps its thread. While one such thread still waits no other is made, and the next call is
/// [`ClipboardError::Busy`]: a compositor that hangs costs one thread, not one for each key press.
#[derive(Clone)]
struct Asking {
    compositor: Arc<dyn Compositor>,
    waiting: Arc<AtomicBool>,
}

/// Says a call has ended when it is let go, a panic's unwinding included.
struct Waiting(Arc<AtomicBool>);

impl Drop for Waiting {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

impl Asking {
    #[cfg(test)]
    fn new(compositor: Arc<dyn Compositor>) -> Asking {
        Asking { compositor, waiting: Arc::default() }
    }

    /// What `call` gives of the compositor, by `deadline`.
    fn ask<T: Send + 'static>(&self, deadline: Instant, call: impl FnOnce(&dyn Compositor) -> T + Send + 'static) -> Result<T, ClipboardError> {
        if self.waiting.swap(true, Ordering::SeqCst) {
            return Err(ClipboardError::Busy);
        }
        let waiting = Waiting(Arc::clone(&self.waiting));
        let compositor = Arc::clone(&self.compositor);
        let (report, reported) = mpsc::sync_channel(1);
        std::thread::Builder::new()
            .name("diacraft-clipboard-wayland-read".to_owned())
            .spawn(move || {
                let answer = {
                    let _waiting = waiting;
                    call(compositor.as_ref())
                };
                // Nobody listens when the program gave up waiting.
                let _ = report.send(answer);
            })
            .map_err(|why| ClipboardError::Failed(format!("no clipboard thread: {why}")))?;
        reported.recv_timeout(deadline.saturating_duration_since(Instant::now())).map_err(|why| match why {
            mpsc::RecvTimeoutError::Timeout => ClipboardError::Timeout,
            mpsc::RecvTimeoutError::Disconnected => ClipboardError::Failed("the clipboard thread stopped".to_owned()),
        })
    }
}

/// A client of the compositor's clipboard.
pub struct Wayland {
    /// While the thread serving our copy runs: `false` once another program took the clipboard.
    held: Option<Arc<AtomicBool>>,
    asking: Asking,
}

/// What a paste error says when there is nothing to paste.
fn nothing(why: &paste::Error) -> bool {
    matches!(why, paste::Error::NoSeats | paste::Error::ClipboardEmpty | paste::Error::NoMimeType)
}

/// The names the clipboard lists, by `deadline`; empty when it holds nothing.
fn listed(asking: &Asking, deadline: Instant) -> Result<Vec<String>, ClipboardError> {
    match asking.ask(deadline, |compositor| compositor.mime_types())? {
        Ok(names) => Ok(names),
        Err(why) if nothing(&why) => Ok(Vec::new()),
        Err(why @ (paste::Error::MissingProtocol { .. } | paste::Error::WaylandConnection(_) | paste::Error::SocketOpenError(_))) => {
            Err(ClipboardError::Unavailable(format!("{why}")))
        }
        Err(why) => Err(ClipboardError::Failed(format!("{why}"))),
    }
}

impl Wayland {
    /// A client, when the compositor answers and has data-control.
    pub fn open() -> Result<Wayland, ClipboardError> {
        // One for the program: a client opened again while a compositor hangs makes no second thread.
        static WAITING: LazyLock<Arc<AtomicBool>> = LazyLock::new(Arc::default);
        let asking = Asking { compositor: Arc::new(Session), waiting: Arc::clone(&WAITING) };
        Wayland::over(asking, Instant::now() + OPEN_BUDGET)
    }

    /// A client over `asking`, when its compositor answers by `deadline`.
    fn over(asking: Asking, deadline: Instant) -> Result<Wayland, ClipboardError> {
        listed(&asking, deadline)?;
        Ok(Wayland { held: None, asking })
    }
}

impl Backend for Wayland {
    fn capabilities(&self) -> Capabilities {
        Capabilities { name: "Wayland data-control", late_render: false, persistence: Persistence::WhileRunning }
    }

    fn write(&mut self, item: Item, deadline: Instant) -> Result<Written, ClipboardError> {
        let (made, left_out) = only_named(make_all(item, deadline)?, |format| !format.mime_names().is_empty())?;
        let sources: Vec<MimeSource> = made
            .iter()
            .flat_map(|(format, bytes)| {
                // Text goes under one name: the crate adds the other text names for it.
                let names = match format {
                    Format::Text => format.mime_names().into_iter().take(1).collect(),
                    _ => format.mime_names(),
                };
                names.into_iter().map(|name| MimeSource {
                    source: Source::Bytes(bytes.to_vec().into_boxed_slice()),
                    mime_type: CopyType::Specific(name.to_owned()),
                })
            })
            .collect();
        let alive = Arc::new(AtomicBool::new(true));
        let flag = Arc::clone(&alive);
        let (report, reported) = mpsc::sync_channel(0);
        std::thread::Builder::new()
            .name("diacraft-clipboard-wayland".to_owned())
            .spawn(move || {
                let mut options = Options::new();
                options.foreground(true);
                match options.prepare_copy_multi(sources) {
                    Ok(copy) => {
                        // Nobody listens when the program gave up waiting: a late copy must not replace a newer one.
                        if report.send(Ok(())).is_ok()
                            && let Err(why) = copy.serve()
                        {
                            log::debug!("the Wayland clipboard stopped serving: {why}");
                        }
                    }
                    Err(why) => {
                        let _ = report.send(Err(why.to_string()));
                    }
                }
                flag.store(false, Ordering::SeqCst);
            })
            .map_err(|why| ClipboardError::Failed(format!("no clipboard thread: {why}")))?;
        match reported.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
            Ok(Ok(())) => {
                self.held = Some(alive);
                Ok(Written { offered: made.into_iter().map(|(format, _)| format).collect(), left_out })
            }
            Ok(Err(why)) => Err(ClipboardError::Failed(why)),
            Err(mpsc::RecvTimeoutError::Timeout) => Err(ClipboardError::Timeout),
            Err(mpsc::RecvTimeoutError::Disconnected) => Err(ClipboardError::Failed("the clipboard thread stopped".to_owned())),
        }
    }

    fn formats(&mut self, deadline: Instant) -> Result<Vec<String>, ClipboardError> {
        let mut names = listed(&self.asking, deadline)?;
        names.truncate(MAX_LISTED_FORMATS);
        Ok(names)
    }

    fn read(&mut self, format: &Format, cap: usize, deadline: Instant) -> Result<Option<Vec<u8>>, ClipboardError> {
        let offered = listed(&self.asking, deadline)?;
        let Some(name) = format.mime_names().into_iter().find(|name| offered.iter().any(|o| o == name)) else { return Ok(None) };
        let wanted = name.to_owned();
        let pipe = match self.asking.ask(deadline, move |compositor| compositor.contents(&wanted))? {
            Ok(pipe) => File::from(pipe),
            Err(why) if nothing(&why) => return Ok(None),
            Err(why) => return Err(ClipboardError::Failed(format!("{why}"))),
        };
        let bytes = read_capped(pipe, cap, deadline)?;
        if *format != Format::Text {
            return Ok(Some(bytes));
        }
        let text = if name == "STRING" { from_latin1(&bytes) } else { String::from_utf8_lossy(&bytes).into_owned() };
        let text = from_system(&text).into_bytes();
        if text.len() > cap { Err(ClipboardError::TooLarge { limit: cap }) } else { Ok(Some(text)) }
    }

    fn owns(&mut self, _deadline: Instant) -> Result<bool, ClipboardError> {
        Ok(self.held.as_ref().is_some_and(|alive| alive.load(Ordering::SeqCst)))
    }
}
