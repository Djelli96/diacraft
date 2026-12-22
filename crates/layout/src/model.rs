//! What a layout takes and gives: the graph, the settings and the refusals.

use std::fmt;

/// The most stand-in nodes a flowchart makes for the layers its connectors cross: a connector that runs over `k` layers has `k - 1` of them.
pub const MAX_DUMMIES: usize = 400_000;

/// The most a size or a gap is taken as, in the caller's unit: past it, the sum of 100,000 of them could not be a number.
pub const MAX_SIZE: f64 = 1.0e7;

/// The way a flow runs, which is the way the connectors point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    TopToBottom,
    BottomToTop,
    LeftToRight,
    RightToLeft,
}
    /// as the pass finds, and set across so that connectors run straight where they can.
    Flowchart(Direction),
    /// A tree (the connectors from the shapes that nothing points to, each shape taken once): a parent over its children, which share the width their own subtrees need.
    /// `run`. `CompactTree { run: Down, level: Right }` is a list read down the page with each level indented to the right.
    CompactTree { run: Side, level: Side },
    /// A tree in rings about its root, a shape's children in the arc of the ring that its own subtree needs.
    Radial,
    /// Every shape of a part of the diagram on one circle.
    Circular,
}
    /// As [`Settings`]: the least space along the page's x and along its y, each a length of at least 0.
}

/// A size as a layout uses it: not below 0, not above [`MAX_SIZE`].
pub(crate) fn size(v: f64) -> f64 {
    v.clamp(0.0, MAX_SIZE)
}
