//! Shape operations: Union, Combine, Fragment, Intersect and Subtract, Join and Trim, and Offset and Fit Curve.
//!
//! **What they do.** Each builds new shapes out of the geometry of the shapes named, or, for Subtract and Fit Curve, changes the shapes named in place (Subtract the first
//! one only), and Offset keeps the originals. The areas the shapes' paths fill
//! are worked out by `craft-pathops` (the path library the Craft apps share: curve-preserving booleans on `kurbo::BezPath`, with refusals and counted limits);
//! what comes out is written back as `Geometry` rows by [`rows`], with the frame of R9, or for Combine carried row by row ([`carry`]).
//!
//! **Join and Trim work on paths, not areas.** [`runs`] reads each operand's stroke as paths (one for each `MoveTo`); [`join`] chains the ones whose ends meet;
//! [`trim`] cuts them where they cross or touch, with [`snap`] moving the end of an open path within the closure tolerance onto the path it touches and
//! [`ops::trim_pieces`] asking the library's Outline for the stretches; [`rows::section_of_run`] writes a path as a section. They are bounded as the others are: the
//! reading is counted, the library's own limits hold, and what they add (the steps of the end search, the cap of 10,000 shapes) is counted and refused in words.
//!
//! **Offset and Fit Curve work on paths too** and share [`runs`] and its writer of rows (with `ArcTo` for the arcs of Fit Curve): [`offset`] is Offset, a
//! stroke outline cut at its caps for an open path and the library's offset for the closed ones of a section, each worked on near its own origin; [`fit`] is Fit Curve
//! The library's refit of every stretch of every shape in one call, arcs found in the input for the circles flag, the rows of a shape changed in place.
//!
//! **Where the conversion lives.** Here in `draw`, beside the commands, and not in `geom` (layer 0): reading a shape's geometry needs its sheet, its master
//! and its poses (the document model, layer 1, and the renderer's reader of a row's cells), and writing it needs the cells' own helpers. The paths and the
//! numbers are plain kurbo values at every step in between ([`ops`] takes and gives `BezPath`s and knows nothing of a document), so the pure part can move to
//! the layer-2 `pathops` crate of the architecture table when a second user needs it.
//!
//! **The steps of a command**, in order, so that a refusal changes nothing (`Session::edit` works on a copy and a refusal leaves the document as it was):
//!
//! 1. [`operand::validate`]: the shapes named exist, share one parent and each meets what the command needs. Nothing is built yet.
//! 2. [`operand::read`]: each operand's shown `Geometry` sections become paths in the **container's** coordinates, which are the page's for a shape on the page
//!    and the group's own frame for a member (a shape's own pose carries its rows there, the groups round it are not part of it). The work is counted
//!    against [`Budget`] before any section is merged or built, so a shape that inherits a huge master costs a count and not a merge.
//! 3. [`ops`]: the path library, in a frame near the origin (the container's coordinates less the middle of what is worked on, so that a small shape far out is
//!    no harder than a small shape near the origin), its refusals mapped to words.
//! 4. [`rows`] writes the loops as sections and works out the frame; [`look`] takes the first shape's text and formatting.
//! 5. [`apply`]: the originals go by the engine's own delete (so glue, guides and jumps are settled as a delete settles them), the produced shapes are put
//!    at the front of the container, what reads them is calculated, and the result is the one undo step the caller's edit makes.
//!
//! **Our choices** that the specification leaves open are in `docs/editing-commands.md` ("Shape operations") and listed in
//! the check list.

mod apply;
mod carry;
mod fit;
mod join;
mod look;
mod offset;
mod operand;
mod ops;
mod rows;
mod runs;
mod snap;
mod ties;
mod trim;

pub(super) use ops::may_cover_area;

pub use apply::{Made, check, run, run_with};
pub use operand::MAX_OPERANDS;
    pub const ALL: u32 = 7;
pub const MAX_PRODUCED: usize = 10_000;
pub const MIN_OFFSET: f64 = 1.0e-4;
pub const MAX_OFFSET: f64 = MAX_WORK_EXTENT / 2.0;

