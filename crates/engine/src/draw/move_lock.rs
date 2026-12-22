//! The move locks: where a move a person asks for meets `LockMoveX` and `LockMoveY` (owner ruling, 2026-11-30: "DiaCraft honours LockMoveX and LockMoveY
//! everywhere ... A drag, the arrow keys, Size & Position and shape.move do not move a locked shape on its locked axis, and they say so in words. A locked member inside a
//! group still moves with its group"; `docs/editing-commands.md`).
//!
//! This is the one place the rule is: every move a person asks for goes through [`MoveLock::hold`] for each shape it names.
//!
//! * **Which moves.** The moves of the shapes a person names: `shape.move` (a drag in the window, the arrow keys, a program's call), `shape.place` (the X and Y of
//!   Size & Position) and `shape.align`. What else changes a shape's place is no move of the person's and reads no lock: a connector's end that follows the shape it is
//!   glued to, a shape held to a guide that moves, the layouts (the org chart's, Auto Space, Move off Page Breaks, a container's list), a drop and its snap, a paste,
//!   a resize and a turn, and a write in the ShapeSheet (a lock does not bar the ShapeSheet). Auto Align is the one layout that reads the locks, for itself:
//!   a shape stays along an axis they hold, and the shapes after it are lined up with it there (`relayout/align.rs`).
//! * **Which axis.** `LockMoveX` holds the shape's `PinX` and `LockMoveY` its `PinY`, or the x and the y of the ends of a one-dimensional shape: the axes of the frame its
//!   pin is in, which is the page's for a shape at the top of the page and for a member of a group that is not turned or flipped, and the group's for a member of one that
//!   is. The other axis moves as asked. A cell an axis holds is **not written**, so a formula in it stays.
//! * **When a lock is on.** When its value is not 0: the value its formula works out to, on the shape or inherited from its master or a style, any number but 0.
//! * **What follows.** Only the shapes named are held. A group's members are not moved by the group's move (their pins are in its frame), so **a locked member goes with
//!   its group**; a shape that follows one named (a member of a container, a callout) follows the distance the shape named went, which its lock may have shortened, and
//!   is not held by its own lock (the project rule, which the ruling's group rule settles).
//! * **The answer.** The shapes a lock held on an axis the move asked for are listed, with words that say why ([`held_words`]); a move that every lock held to nothing is
//!   no undo step and still says why.

use std::collections::HashMap;

use diacraft_doc::{Document, ShapeRef, SheetRef};
use diacraft_sort::SharedSort as _;

use super::Problem;
use super::read::Reader;
use super::route::P;
use super::scan;
use crate::snap::{Axis, SnapMark};

    pub const NONE: MoveLock = MoveLock { x: false, y: false };
    pub fn any(self) -> bool {
    fn words(&self) -> String {
/// Where a drag puts each shape it moves: the rule of [`hold_named`], read once for a drag and then asked at each distance of the pointer, so
    held: HashMap<u32, [P; 2]>,
    /// Whether every shape the drag moves is held all along x (and y): no ghost moves on that axis.
    all: (bool, bool),
mod tests {
    #![allow(clippy::unwrap_used)]

}
