//! The figures of the IDEF0 Diagram Shapes, drawn as FIPS PUB 183 describes its boxes, arrows and diagram form, in DiaCraft's own drawing.

use super::draw::{BOX, OVAL, line, on, open, poly, shown_when_false, solid, to};
use crate::stencil::PathSpec;

/// The Activity box, its members' text over a plain square-cornered box.
pub(super) static BOX_ONLY: [PathSpec; 1] = [BOX];

/// A member that only holds text.
pub(super) static NO_PATHS: [PathSpec; 0] = [];

/// A plain arrow from the begin to the end, with a filled head: the one-legged boundary arrow and the solid connector draw their own (their line ends are none). The head's length is a tenth
/// of an inch (rewritten by the finisher to a fixed length).
pub(super) static ARROW: [PathSpec; 2] = [open(&[to(0.0, 0.0), on(1.0, 0.0)]), poly![(0.9, 0.5), (1.0, 0.0), (0.9, -0.5)]];

/// The label's squiggle: a short zigzag from the text's corner to the arrow, shown when `User.Squiggle` is not 0.
pub(super) static SQUIGGLE: [PathSpec; 2] =
    [shown_when_false("User.Squiggle=0", false, &[to(0.0, 0.0), on(0.45, 0.35), on(0.35, 0.65), on(1.0, 1.0)]), open(&[to(0.0, 0.0), on(0.0, 0.0)])];

/// A small filled dot.
pub(super) static DOT: [PathSpec; 1] = [OVAL];

/// The diagram form's frame.
pub(super) static FRAME: [PathSpec; 1] = [solid(&[to(0.0, 0.0), on(1.0, 0.0), on(1.0, 1.0), on(0.0, 1.0), on(0.0, 0.0)])];

/// One field of the strip along the bottom.
pub(super) static FIELD: [PathSpec; 1] = [line![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)]];
