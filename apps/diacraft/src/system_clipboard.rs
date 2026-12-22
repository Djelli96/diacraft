//! The window's system clipboard on the desktop: `diacraft-clipboard`'s service as the window's host.
//!
//! The window hands over an item on its own thread, so it waits a short time at most ([`PUT_WAIT`]): when the system does not answer in time the write goes on,
//! and the window hears how it ended ([`Put::Running`]). A system with no clipboard client (a compositor without data-control, GNOME's) refuses at once, and the
//! window gives the labels to egui's clipboard instead. A read is never waited for: it runs on the service's thread after every write made before it
//! (`diacraft_ui_egui::system_clipboard::read_offer`). Paste Special's list of the formats held and its read of one format run there the same way
//! (`list_formats`, `read_format`). Text fields keep egui's own clipboard (eframe's `clipboard` feature), but for
//! Copy and Cut of selected characters in a shape's text box, whose rich form comes here as an item.

use std::time::{Duration, Instant};

use diacraft_clipboard::{ClipboardError, Item, Pending, Service, WRITE_BUDGET, Written};
use diacraft_ui_egui::system_clipboard::{
    Listed, OneRead, PasteFormat, PendingAnswer, PendingOffer, PendingPut, Put, ShapesOffer, Snapshot, Wake, list_formats, list_paste_formats,
    read_format, read_offer,
};

/// An answer as the window takes it, with what was left out logged.
fn said(answer: Result<Written, ClipboardError>) -> Result<Written, String> {
    answer.map_err(|why| why.to_string())
}

struct Writing(Pending<Written>);
struct Reading(Pending<ShapesOffer>);
/// A read that could not be made, as an offer.
fn offer_of(why: ClipboardError) -> ShapesOffer {
    match why {
        ClipboardError::Closed | ClipboardError::Unavailable(_) => ShapesOffer::Unavailable,
        other => ShapesOffer::Unreadable(other.to_string()),
    }
}
struct Answering<T>(Pending<T>, fn(ClipboardError) -> T);
/// An answer known at once.
struct Known<T>(Option<T>);
/// An offer known at once.
struct Ready(Option<ShapesOffer>);
    }
}
