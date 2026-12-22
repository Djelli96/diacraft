//! Printing: what a print of the drawing is, planned and written as a PDF.
//!
//! The engine never reaches a printer. It works out which sheets of which paper a print takes ([`plan`]), describes them for a program
//! ([`describe`], `file.print_preview`), and writes what would be sent as a PDF with a page for each sheet ([`pdf`], `file.print`). A window
//! hands those bytes to the system's spooler, a program to a file; the plan and the bytes are the same either way, so a test of the file is a
//! test of the print. The rules are in `diacraft_render::print`.
//!
//! **What a print covers** ([`Pages`]) is the Print view's **Print What**: every page
//! that prints, the current page, the part of a page in view (**Current View**), the shapes selected on a page (**Print Selection**) or a range of
//! the pages that print (**Custom Print**). A program names it with `scope` and its own params ([`Pages::from_params`], [`Pages::params`]); the
//! window gives its page on view, its view and its selection. No command of this file opens the Print view.

pub use kurbo::Rect;
use serde_json::{Map, Value, json};

use crate::error::{Result as CmdResult, bad};

pub use diacraft_pdf::{PrintOptions, Printed, TextMode};
pub use diacraft_render::print::{
    JobPlan, MAX_PAGES_PER_JOB, MAX_SHEETS_PER_JOB, MAX_SHEETS_PER_PAGE, Orientation, PagePlan, Paper, PrintColor, PrintError, Run, Sheet, paper,
    printable_pages,
};
pub const MAX_PRINT_SHAPES: usize = 1 << 20;
    /// The zone the date and time fields are told in. `None` is the computer's own, asked when a field needs it (owner's ruling of 2026-12-12: the local
    /// The region whose formats the date and the time are written in, a BCP 47 tag (`en-US`); `None` is the system's (owner's ruling of 2026-12-12:
    /// the system's regional formats).
    pub region: Option<String>,
}

/// The forms of the fields ((f); owner's ruling of 2026-12-12): the region's short date for `&d`, its full date for `&D` and its
/// The short date and the time with seconds of `at` in the system's regional formats (owner's ruling of 2026-12-12), the narrow no-break space written as a
pub use crate::cmd::print_snapshot;

    /// The params of `file.print` and `file.print_preview` that name this scope: what [`Pages::from_params`] reads back.
/// no saved value ([`with_worked_cache`]): a page that takes twenty sheets works each of its cells out once and spends the document's steps in all, where a frame for
/// each sheet worked a cell that two sheets draw out twice and spent the steps of a frame twenty times. (A one-page export draws one frame, so its frame's steps are its whole
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    /// Owner's rulings of 2026-12-12: the date and time fields are the computer's local date and time, written in the region's formats: in the United
    /// F: `&t` prints the time with seconds and `&T` hours and minutes, both on the 24-hour clock (owner's ruling of 2026-12-12).
        let fields =
            us(PrintOrigin { unix_seconds: Some(a_summer_night()), zone: Some(zone), ..PrintOrigin::default() }).fields(&Document::new_blank());
            let origin = PrintOrigin {
                unix_seconds: Some(a_summer_night()),
                zone: Some(zone.clone()),
                region: Some(tag.to_owned()),
                ..PrintOrigin::default()
            };
        assert!(
            german.long_date.contains("Mittwoch") && german.long_date.contains("Juli") && german.long_date.contains("2009"),
            "{}",
            german.long_date
        );
}
