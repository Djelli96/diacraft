//! The drawing scale a built-in master is drawn at (plan 0.2.6).
//!
//! A master carries a drawing scale of its own on its master page sheet (`PageScale` over `DrawingScale`), and a drop compares it with the page's by the range of eight
//! (`draw/drop_scale.rs`). Floor-plan, site and plant masters stand for real objects and are drawn to scale; plan symbols and drawing aids matter by their size on paper. **One
//! table per stencil** ([`StencilScale`], in `scale/table.rs`) says, for each unit variant, the scale the stencil's masters are drawn at, what it rests on ([`Grade`]), how a family's size of
//! a master reads ([`Basis`]), the masters that differ ([`MasterScale`]) and the sizes the tester measured on template pages ([`Measured`]). **The table is the single place to correct**: a
//! changed scale changes the scale a master is built at and, for a size on paper, its size in drawing units, with no edit of a family.
//!
//! * Our rule: a master whose stencil has a row is built at the row's scale, or at its own [`MasterScale`] where one is given; every other master is built at 1:1, as
//!   before. A master's stencil is the first part of its id (`walls-shell-structure.door`); a row also holds the stencils its `also` names (an older set of the same masters).
//! * Our rule: a family writes a master's size as its source gives it, and the row's [`Basis`] says how that reads. [`Basis::Paper`]: the size on the
//!   master's paper (a metric map master's M5, which the tester measured on a blank page at 1:1, where a scaled master was antiscaled); the build multiplies it by the scale's denominator,
//!   once, into the size in drawing units the master holds. [`Basis::Drawing`]: the size in drawing units already (a US sample's or a template drop's size, a master that sizes itself
//!   from its data). A drop then follows the range of eight, which never scales a second time within it.
//! * Our rule: a master with one identity (no US and metric size of its own) is one master in a drawing, whichever page it is dropped on first, so it takes
//!   the **metric** scale of its row on every page. A master with two sizes takes the scale of each size's units.
//! * Our rule: where no source gives a stencil's US scale, the US variant is built at the metric ratio, and the row grades it [`Grade::Unknown`]: a provisional
//!   choice, not an observation.
//! * Our rule: a drawing keeps the masters it holds. A drop of a master the drawing has reuses it, so a correction of the table reaches new drawings and
//!   masters a drawing does not hold yet, and never changes a saved drawing, its masters, its shapes or its units.
//! * Our rule, never crash: a scale that is not a finite number above 0 reads as 1:1, and a size in drawing units that would not be a finite number within
//!   [`crate::draw::MAX_COORD`] is the family's size as it is.
//!
//! **What a master's figure holds.** Shares of the box follow the size. A fixed length in a master's figure, its points or its rows is a length in **drawing units** of the master (a scaled
//! master holds every length at its own scale): a family writes a paper length as [`Ratio::drawing_of`] of it, and reads the master's size in drawing units from
//! [`MasterSpec::size_in`], never from `MasterSpec::width`. Text sizes and line weights are lengths on paper on every page and are not scaled.
//!
//! **What is not known** stays said: a row's `unknown` words, a measured size that no scale explains ([`Note::Unexplained`]) and the US scales no source gives.

#![allow(
    dead_code,
    reason = "the vocabulary the map and plan families of 0.2.6 are written in: a part of it is read when the family that needs it lands"
)]

use std::collections::HashMap;
use super::meta::Units;
use super::{MasterSpec, put};

mod table;
impl Ratio {
    /// 1:1, an inch to an inch: what every master was drawn at before this table, and what a paper-sized symbol or drawing aid is.
impl Grade {
    /// The word a listing and a report use.
    pub(crate) fn word(self) -> &'static str {
        match self {
            Grade::Measured => "measured",
            Grade::Lists => "lists",
            Grade::Sample => "sample",
            Grade::Plausible => "plausible",
            Grade::Rule => "rule",
            Grade::Unknown => "unknown",
        }
    }
}

/// What kind of masters a stencil holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    /// Floor-plan, site and plant masters drawn to scale: real objects.
    Plan,
    /// Plan symbols whose size on paper matters.
    Symbols,
    /// Map pieces, used at 1:1.
    Map,
    /// Drawing aids (callouts, dimensions, title blocks), paper-sized.
    Aids,
    /// Rack equipment drawn to scale.
    Rack,
    /// Mechanical assembly parts.
    Assembly,
}
    /// The page of a built-in template (the id) of the measured unit variant, its first page.
    pub kind: Kind,
    pub measured: &'static [Measured],
    /// What no source says yet, in words.
    pub unknown: &'static [&'static str],
}

impl StencilScale {
    /// The scale of `units`.
    pub(crate) fn of_units(&self, units: Units) -> UnitScale {
        match units {
            Units::Metric => self.metric,
            Units::Us => self.us,
        }
    }

    rows: &'static [StencilScale],
    index: HashMap<&'static str, &'static StencilScale>,
        Tables { rows, index }
    }

    /// The rows, in the table's order.
    pub(crate) fn rows(&self) -> &'static [StencilScale] {
        self.rows
/// The table the calling thread's builds read: the shipped one, or the one a test installed ([`install`]).
pub(crate) fn current() -> &'static Tables {
    #[cfg(feature = "test-support")]
    if let Some(installed) = INSTALLED.with(std::cell::Cell::get) {
/// The scale `spec` is built at for a page of `units`: its own where the table gives one, else its stencil's; `None` for a master whose stencil has no row (1:1, as before).
/// page sheet the build writes at 1:1 as before.
#[cfg(feature = "test-support")]
thread_local! {
    static INSTALLED: std::cell::Cell<Option<&'static Tables>> = const { std::cell::Cell::new(None) };
}

/// For as long as it lives, the calling thread's builds read the table it was made with in place of the shipped one ([`install`]). Not `Send`: it is the thread's.
#[cfg(feature = "test-support")]
pub struct Installed {
#[cfg(feature = "test-support")]
/// Makes the calling thread's builds read `rows` in place of the shipped table: a test's correction of the table. Leaks the index it makes: a test makes a few.
#[cfg(feature = "test-support")]
#[must_use]
pub(crate) fn install(rows: &'static [StencilScale]) -> Installed {
#[cfg(test)]
mod tests;
