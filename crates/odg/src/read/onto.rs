//! An end that LibreOffice glued to another connector (the owner's ruling Q-CG2, 2026-12-05, as the spec is written).
//!
//! A `draw:connector` whose `draw:start-shape` or `draw:end-shape` names another `draw:connector` is glued to it by LibreOffice, which puts the end at the connector's own end or at the middle
//! of it whatever the file says. The reference application never glues to the whole of a connector: it glues to a connection point it adds. So the reader does the same: the end is
//! **point glue to a row at the place the file draws the end** (the form: plain values in the target's frame, `DirX`, `DirY`, `Type` and `AutoGen` 0), and it replaces the whole-shape glue
//! for a one-dimensional target.
//!
//! * **The place is the file's.** The end keeps the place its `svg:x1` or `svg:x2` and `svg:y1` or `svg:y2` give, on the connector or off it.
//! * **A point the connector has is taken.** A connector read from a file has the four standard points of its frame (top, left, bottom, right, rows 0 to 3), which for a connector's
//!   line are its begin (row 1), its middle (rows 0 and 2) and its end (row 3); an end the file draws within a millionth of an inch of one takes the first, and an end at the place of a row
//!   an earlier end added (to the millionth of an inch) takes that row. Any other place adds a row, numbered from 4 in the order of the file, **and no connector is given more than
//!   [`MOST_ROWS`]**: an end past that is read as it was before this rule, glued to the whole of the connector.
//! * **Both of a pair are found in pass 1**, so that the connector that is read first holds the row's number and the target, read before or after, holds the row.
//! * **A loop is free.** Ends that name each other round a ring of connectors would make cells that read each other: they are left free at the file's place, with a warning. The rings are
//!   the strongly connected parts of the connectors that name each other, found in one search that looks at each connector and each end once.
//! * **What is left alone:** a connector with a `draw:transform`, or one that lists `draw:glue-point` elements of its own, is no target (its rows are not the four standard ones, or its frame
//!   is not the line's), and an end of a connector with a transform is not converted: those ends are glued to the whole of the shape as before.

use std::collections::{HashMap, HashSet};

/// The glue of every end of `seen` that names a plain connector. `by_name` finds an element by the name an end gives, and `id_of` the model `ID` of an element that the page models.
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

}
