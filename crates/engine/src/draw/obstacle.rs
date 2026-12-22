//! What a connector's route goes round: (the connector routing design, section 1.2), and the write that gluing makes.
//!
//! For a connector at the top level of a page, an **obstacle** is a shape of the same page's top level that is
//!
//! 1. **two-dimensional**, not a guide, not deleted from its master, with a box of finite numbers inside [`MAX_COORD`] that has an area;
//! 2. **placeable**: its effective `ObjType`, read by mask, has flag 1 and not 4, **or** holds none of flags 1, 2 and 4 and a connector has an end glued to it
//!    (the 0, "the application chooses, by what the shape is joined to", and the first choice of the Placement behavior list). A group whose `ObjType` holds 8 and not 1
//!    is no obstacle itself, glued or not, and **its members are taken by the same rule**, down to [`MAX_MEMBER_DEPTH`] levels (**design call**: a group of 9 is one obstacle);
//! 3. **on a layer that is shown**, or on no layer (**design call**: a shape the person cannot see bends no route; the hidden).
//!
//! Rule 4, **the exemption** (a shape whose box holds an end of the connector is no obstacle for it), is the router's and the connector's: it is given, which knows
//! the ends. An obstacle is **its box on the page**, level and upright: the box round the four corners of its frame ([`Reader::corners`]), so a turned shape is the box that holds it and an
//! ellipse or a triangle is its box (**design call**).
//!
//! **Routing through**: an obstacle whose effective `ShapePermeableX` is 1 does not block level legs, and one whose `ShapePermeableY` is 1 does not
//! block upright legs ([`ObstacleFacts::pass_x`], [`ObstacleFacts::pass_y`]).
//!
//! **Gluing writes `ObjType` 1** (owner 2026-11-25): a connector glued to a shape that reads none of the flags 1, 2 and 4 writes a local `ObjType` of the flags it
//! held and 1, in the same undo step as the glue ([`make_placeable`]); a shape that reads 1, 2 or 4 is not written, and a cell a `GUARD` protects is left as it is (the glue is made all
//! the same: a refusal would be worse than a shape that is no obstacle).
//!
//! **What it costs.** A shape is read by a fixed number of cells; a walk of a group's members is charged, one for each shape looked at, to the `budget` the caller gives and stops
//! when it is spent, saying so; a page's layers are read once for a call ([`HiddenLayers`]); the shapes a connector is glued to are found by one pass over the page's `Connect` rows
//! ([`glued_to`]).

use std::collections::{HashMap, HashSet};

use diacraft_doc::{CellAddr, CellEdit, CellWrite, Document, Owner, Shape, ShapeRef, ShapeType, SheetRef, Value, WriteOrigin, WriteOutcome};

use diacraft_route::{Step, Work};

use super::layers::{self, Layer};
use super::read::Reader;
use super::route::P;
use super::{MAX_COORD, Problem};
/// (Not [`super::MAX_GROUP_DEPTH`], which is how deep a person may nest groups.)
#[allow(dead_code, reason = "read by the router's caller, which is not built yet")]
pub(crate) fn read_obstacle(reader: &Reader<'_>, at: &ShapeRef, glued: bool) -> Option<ObstacleFacts> {
#[allow(dead_code, reason = "the oracle of the kept scene's tests and the router's caller, which is not built yet")]
/// What [`candidates_below`] keeps for the top-level shape `top`, read here with the rest (no facts given, no work charged): **every** two-dimensional shape of the walk, an obstacle or not, in
/// document order. The oracle of the kept scene's tests holds the scene to it, and to the rule that the first such shape holds an `ID`, obstacle or not.
#[cfg(test)]
// How many references to members were made, for the test that holds the read of a huge group to its budget. Not kept outside tests.
#[cfg(test)]
thread_local! {
    pub(crate) static MEMBER_REFS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

    #[cfg(test)]
    MEMBER_REFS.with(|c| c.set(c.get() + 1));
    Some(ShapeRef { owner: group.owner, path })
}

/// Owner, 2026-11-25. Makes shape `target` of page `page` placeable because a connector is glued to it: a two-dimensional shape that reads none of the flags 1, 2 and 4
#[cfg(kani)]
mod kani_proofs;

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use std::sync::Arc;

    use diacraft_doc::{Cell, CellName, Connect, Connects, ShapeList, Sheet};

    use super::super::layers::{Settings, add_layer, set_layer};
    use super::super::page_mut;
    use super::*;
        MEMBER_REFS.with(|c| c.set(0));
        assert!(MEMBER_REFS.with(std::cell::Cell::get) <= 6, "no reference to a member past the one that was refused");
        MEMBER_REFS.with(|c| c.set(0));
        let made = MEMBER_REFS.with(std::cell::Cell::get);
        assert_eq!(
            [own(1), own(2), own(3), own(4), own(5), own(6), own(7)],
            [Some(1.0), Some(9.0), Some(1.0), Some(4.0), Some(2.0), Some(17.0), None]
        );
}
