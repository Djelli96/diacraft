//! Compare Drawings: the changes between **this** drawing and **another** one, as a list of items a person or a program reads.
//!
//! **It changes nothing.** The walk reads both drawings and answers: no undo step, no unsaved mark, and no file but the results file a caller asks for ([`crate::cmd`], `drawing.compare`).
//!
//! * Pages are paired by `ID`, then by name (without regard to case), then by place among those left; shapes by `ID`, then by `UniqueID`; masters by `UniqueID`, then
//!   by name; styles and layers by name. What is left over is added or removed, and **nothing is paired by guess**. A pair of shapes the `ID` joins whose two `UniqueID`s differ is no pair: it is
//!   two shapes that were given one number.
//! * Each change is one [`Kind`] with a stable id. Values are compared **by value**, by the rules of the check after a save (a number in another unit, a colour in
//!   another spelling and a value a style gives where the shape held it are no change); a formula that gives the same value is no change unless the call asks for formulas. A cell that holds the
//!   same formula on both sides and works out to another value because something it names changed is **derived**, and is not listed (its cause is). The frame cells of a shape (`PinX`, `Width`,
//!   `Angle`, a connector's ends) are always judged by value: a connector the routing moved is a `moved` change. A member of a group is compared in the group's own coordinates, so a
//!   group moved as a whole is one change.
//! * The walk is charged in steps against [`crate::check::compare::budget`]; past it the comparison stops and says so (`cut`). At most [`MOST_ITEMS`] items are listed
//!   and `counts` stays exact for what was walked.
//!
//! Which drawing is older decides the words: `was` is always the older drawing's value and `now` the newer one's, and a shape only in the newer drawing is added.

mod kind;
mod org;
mod sheets;
mod show;
mod walk;

use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeMap, HashSet};

use diacraft_doc::{Document, Resolver};
use serde_json::{Value, json};

pub use kind::{ALL, GROUPS, Group, Kind, group_of};

use crate::check::cells::{ColourTable, FaceTable};
use crate::check::meter::{Meter, Stop};
mod tests;
