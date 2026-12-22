//! A connector's end whose terminal is another connector (the edge terminal): **point glue to a connection point the
//! reader adds** on that connector.
//!
//! * **The place** is draw.io's, from the other connector's points as the reader placed them (its two ends and its waypoints, before a change routes anything): a **fixed** end
//!   (`exitX` and `exitY`, or `entryX` and `entryY`) at those shares of the box of the points plus its `Dx` and `Dy` px, with no flip and no outline, since a connector has none; a **floating**
//!   end half way along the path through them.
//! * **The row** is appended to the other connector's `Connection` section, which a connector has no other of. A fixed end's `X` is `Width*<a>` and its `Y` is `Height*0.5` plus `d`, `a` the
//!   share of the place along the line from the connector's begin to its end and `d` its distance to the left of that line, so a stretch or a turn keeps it. A floating end's row is the
//!   **middle of its own path** ([`MIDDLE_X`], [`MIDDLE_Y`]), so that it stays there when the connector is routed again. An end within half a px of a row of its own kind already
//!   added takes that row. A connector holds at most [`MOST_ROWS`] of them; an end past them is free.
//! * **The order** ([`Rounds`]): the connectors that end on no connector are made first. Then each round places every end whose terminal connector has both its ends placed; the rounds
//!   stop when one places none. A chain of connectors on one another is so placed from its far end. An end still waiting is on a loop of connectors, and is free. There are never more
//!   rounds than such ends.
//! * **Work.** Each end is charged to [`Unit::ModelItems`] before it is placed; a connector's points are measured once, when the first end is placed on it; the rows are found in a grid
//!   ([`points`](super::points)) and charged as it visits them. The rows are charged to the memory of the model before they are made.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Row, Section, Shape};

use super::ends::{End, Glue, Which};
use super::kit::{self, Forms, length, plain, round9};
use super::labels::Way;
use super::perimeter::Xf;
use super::points::{self, Base, Grid};
use super::{Builder, cost};
use crate::cells::{CellId, Graph, Link, Role};
use crate::error::DrawioError;
use crate::geom::{Pt, Rect, clamp_px};
pub(super) const MOST_ROWS: usize = 4_096;
pub(super) struct Rounds {
    pub(super) fn new(graph: &Graph, connectors: &[CellId]) -> Rounds {
    pub(super) fn is_empty(&self) -> bool {
    pub(super) fn waits(&self, pos: usize) -> bool {
    pub(super) fn wanted(&self, pos: usize) -> bool {
    pub(super) fn round(&mut self, made: &[usize]) -> Vec<(usize, Which, usize)> {
    pub(super) fn placed(&mut self, pos: usize) -> bool {
    pub(super) fn left(&mut self) -> Vec<usize> {
    pub(super) fn add_target(&mut self, pos: usize, target: Target) {
        self.targets.insert(pos, target);
    }

    pub(super) fn target(&mut self, pos: usize) -> Option<&mut Target> {
    pub(super) fn take_targets(&mut self) -> Vec<(usize, Target)> {
pub(super) struct Target {
/// Where a connector's own frame lies: its line in the frame its cells are measured in ([`Line`](super::edges::Line) and [`Space`](super::edges::Space)).
pub(super) struct Axes {
    pub(super) space: super::edges::Space,
    pub(super) line: super::edges::Line,
    fn local(&self, p: Pt) -> (f64, f64) {
        self.line.to_frame(self.space.map(p))
    }
}

    pub(super) fn new(reading: &mut Reading<'_>, id: u32, points: &[Pt], axes: Axes) -> Result<Target, DrawioError> {
    pub(super) fn place(&mut self, reading: &mut Reading<'_>, style: &Style, which: Which) -> Result<Option<End>, DrawioError> {
    fn section(&self, forms: &mut Forms<'_>) -> Result<Option<Section>, DrawioError> {
                    let x = if width > 0.0 { points::shifted(forms, "Width", a, width, 0.0)? } else { length(round9(row.local.0)) };
            rows.push(kit::row(ix, None, vec![("X", x), ("Y", y), ("DirX", plain(0.0)), ("DirY", plain(0.0)), ("Type", plain(0.0))]));
        }
        section.rows = rows.into();
        Ok(Some(section))
    }
}
    pub(super) fn add_rows(&mut self, reading: &mut Reading<'_>, target: &Target, shape: &mut Arc<Shape>) -> Result<(), DrawioError> {
