//! A route goes round the shapes it is glued to, and not through them.
//!
//! A connection point faces a way (`DirX`, `DirY`, carried through the shape's turns, flips and groups: [`super::read::ConnectionPoint`]), and a
//! route leaves the point that way. A flip or a turn can carry the point to the far side of its shape from the shape at the other end, and rules 2
//! to 6 of [`super::route`], which know the two ends and nothing about the shapes they stand on, then lay a leg across the shape, or hook over its
//! top by a standoff, which is still across it. Here the two boxes the ends stand on (the begin shape's and the end shape's,
//! them) are known:
//!
//! * a route of rules 1 to 6 that no leg of which enters a box is kept as it is;
//! * otherwise the route is the **shortest** of a family that leaves each end along its direction by a standoff and goes round the boxes by a
//!   standoff past their edges: three middle legs (across, along, across, or the reverse) whose lines are the ends' own, the middle between them, or a
//!   standoff past each box and past both ends. Length and [`route::BEND_COST`] for each bend choose; a tie goes to the first of the candidates, which
//!   is fixed. A candidate with a flaw (a leg that doubles back, a repeated vertex, two legs over each other) is no candidate;
//! * an end inside its own box (a connection point at the middle of a shape) or leaving it inwards has no box to leave: that box is no obstacle;
//! * when no candidate is clear (the shapes overlap, the ends are inside each other's boxes) the route of rules 1 to 6 stands.
//!
//! The boxes are the only obstacles. Full routing (round every shape, spread parallel legs, the other styles) replaces this and nothing else.

use super::route::{self, BEND_COST, Dir, JOG, P, STANDOFF, Turn, directions, dot, flaws, length_of, near, step, sub, tidy};

/// Whether the segment `a` to `b` goes into the box (Cyrus and Beck's clipping against its four sides, each moved in by [`INSET`]).
#[cfg(test)]
/// [`enters`] for the box grown by `margin` on every side (a distance).
/// The shortest clear route of the family (see the module documentation), trying the full standoff at both ends first and a half one where that
/// finds nothing.
mod tests {
    use super::*;

}
