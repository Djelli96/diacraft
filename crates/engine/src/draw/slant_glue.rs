//! (ours; on census, read 2026-12-12; the owner's ruling (a), census first):
//! where the two ends of a right-angle connector go when both are
//! glued to the whole of two boxes that lie on a slant from each other, apart on both axes, or apart on one and touching on the other.
//!
//! The census read a Dynamic connector glued to the whole of two 2 by 1 inch rectangles, A at (1, 9) and B at (9.25, 1.0625): its begin at the middle of A's **bottom** side and its
//! end at the middle of B's **left** side, a route of one bend. With the two places set as one Rotate Right leaves them, A at (9.59375, 8.65625) and B at (0.65625, 1.40625), it read
//! the begin at the middle of A's bottom side again and the end at the middle of B's right side. The pair nearest each other and LibreOffice's best route
//! both took A's right side and then its left, a route of two bends. Read a long, low slant, A at (6.75, 6.25) and B at (0.75, 4.75): the begin at the
//! middle of A's bottom side, (6.75, 5.75), and the end at the middle of B's right side, (1.75, 4.75). Read fresh connectors. A at (2, 8) and B at (9, 7), whose
//! boxes touch up and down: drawn from A to B, from (3, 8) on A's right side to (9, 7.5) on B's top; drawn from B to A, from (8, 7) on B's left side to (2, 7.5) on A's bottom.
//! A at (2, 8) and B at (6, 5.5): from (2, 7.5) on A's bottom to (5, 5.5) on B's left side. Read fresh connectors too. A at (6.75, 6.25) and B at (0.75, 4.75),
//! 0.5 in apart up and down: from (6.75, 5.75) on A's bottom to (1.75, 4.75) on B's right side, as after the turn. A at (2, 8) and B at (10, 6.75), 0.25 in apart up and down:
//! from (3, 8) on A's right side to (10, 7.25) on B's top. Read A at (2, 8) and B at (10, 6.625), 0.375 in apart up and down: from (3, 8) on A's right side to
//! (10, 7.125) on B's top; and A at (2, 8) and B at (4.5, 6.75), 0.25 in apart up and down and only 0.5 in across: from (3, 8) on A's right side to (4.5, 7.25) on B's top,
//! so the gap up and down decides, not its ratio to the gap across.
//!
//! **The rule.** The begin leaves its box by the top or the bottom side, the one that faces the other box, where the two boxes are apart up and down by more than three
//! eighths of an inch ([`SIDE_GAP`]), and by the left or the right side, the one that faces the other box, where they are apart up and down by that or less, or touch. The
//! end is at the middle of the side of its box that faces the begin's side across the other axis, so that the begin's first leg and the end's last meet in one bend. All
//! fourteen readings fit it. The readings put the edge somewhere in [0.375, 0.5) inches; the choice is 0.375 in, the page's default `AvenueSize` (the space Layout and
//! Routing keeps between shapes), as a fixed length; whether the edge follows that cell is not read. Four rules built before it failed: the side the line
//! between the middles leaves the begin's box by gave the long, low slant A's left side, the axis on which the middles are nearer gave the touching pair A's bottom, "up or
//! down wherever the boxes are apart up and down" gave the quarter-inch pair A's bottom, and an edge of a quarter inch gave the 0.375 in pair A's bottom.
//!
//! **Where it holds**, and nowhere else: a right-angle connector (not straight, curved or centre to centre); both ends glued to the whole of two shapes; each shape's box square to
//! the page with an area; the boxes apart on both axes, or apart on one and touching on the other (a pair that shares a stretch of an axis takes; a pair that
//! overlaps, or touches at a corner, keeps); each place a connection point of its shape where the shape has points, and on its box where it has none.
//! A connector of an `.odg` file, and every connector of a drawing that came from one, keeps, since LibreOffice places their ends whenever it loads the file. The
//! callers are in `glue.rs`.
//!
//! Our rule (on census, read 2026-12-12; the owner's ruling (a)): two boxes that share a stretch of one axis and are
//! apart on the other. The census read two 2 by 1 inch rectangles, A at (3, 6) and B at (6, 6.5), sharing y 6 to 6.5: the connector one straight leg through the middle of the
//! shared stretch, from (4, 6.25) on A's right side to (5, 6.25) on B's left side; with the two where one Rotate Right leaves them, A at (4.25, 7.25) and B at (4.75, 5.25),
//! sharing x 3.75 to 5.25, from (4.5, 6.75) on A's bottom side to (4.5, 5.75) on B's top side. The ends are on the sides that face each other, at the middle of the
//! shared stretch, on the box even where the shape has connection points (neither end the census read is at a rectangle's point), so the route is one straight leg. Boxes in
//! line (census) share the whole of a side, and their ends are the middles of the facing sides, as before. The same limits hold as. A shape
//! that fills its box only in places (a diamond, a circle, a triangle) has each end moved along the leg onto the outline it draws (`on_outline.rs`).
//! Where no line of the stretch meets both outlines near their box sides, a connector DiaCraft routes goes to the nearest connection points on the sides that face each
//! other (`facing.rs`), and a file's connector takes the rules of boxes that overlap.

use super::route::P;

mod facing;
mod on_outline;

/// Boxes apart up and down by this or less (drawing inches) are left by the side, as boxes that touch: census read 0.375 in left by the side
/// and half an inch left by the bottom, so the edge is a fit within [0.375, 0.5); 0.375 in is the page's default `AvenueSize`.
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

}
