//! A connector's route as `svg:d` and `svg:viewBox` (the connector rows):
//! the writer's half of what `read::connectors::route` reads.
//!
//! **The writer does not route.** It writes the route the model has, as a path, when the model's route differs from the file's (a command of the
//! engine rerouted the connector, because the connector or a shape it is glued to moved). A save that no such command preceded keeps `svg:d`
//! as the file has it, whatever the route's marker says: the marker (`User.DiaCraftRoute`) says the engine may route
//! the connector again, and this crate never does.
//!
//! **The form** is LibreOffice's: an absolute `M` at the start in hundredths of a millimetre from the page's top left, then relative
//! commands to the end (`h` and `v` for a segment along an axis, `l` for any other, `c` for a cubic); and `svg:viewBox="0 0 <w+1> <h+1>"`,
//! the extents of the route's points in the same units, each one more, which the 1.3 schema requires on every connector. Every point is
//! rounded to a whole hundredth of a millimetre once and the commands are the differences of the rounded points, so the path ends where the
//! route does, to the unit.
//!
//! **What it reads**: the rows of the connector's `Geometry` section 0, `MoveTo` first, then `LineTo` and `NURBSTo` rows (one cubic with its
//! two control points, in the form the reader writes). The rows are in the connector's own frame (its begin the origin, its x axis toward
//! its end); the points are taken to the page through the map of the group around it. A route of any other row, or of a second `MoveTo`, is
//! [`Route::Unreadable`], and the writer keeps the file's path and says so. **A curve of one straight leg is that leg** wherever a route the
//! model holds is compared or placed (writes a curved connector of one leg as a cubic). The curve of a new curved connector is
//! written as the cubics that draw it ([`curve`]).
use super::own;
use super::poly::spline_pieces;
use crate::read::Affine;
use crate::read::geometry::Tokens;

///   exactly (the owner's ruling (a) on the review, 2026-11-20). None is put in where nothing moves.
/// * **Every other byte is copied as it is written**: the commands, the separators, the numbers that do not move, the other coordinates. A number that moves is written to
///   [`LEAST_PLACES`] places after the point, or to the places it had when it had more, up to [`MOST_PLACES`] (ruling (b): a shift that cut `100.00003` to `100` would turn an
mod tests {
    use diacraft_doc::{Cell, CellName, Section, Value};

    use super::*;
    use crate::read::geometry;
    const CUBIC: &str = "NURBS(1,3,1,1,2.5,1,0,1,2.75,1,0,1)";

    /// The milestone-1 rerun's W1: a route is the same route in whatever rows it is spelled. The corners leave out a hop (the chord's two ends lie on its
            let mut sheet =
                connector(vec![(Some(0), vec![row("MoveTo", 0.0, 0.0, &[]), row("LineTo", 5.0, 0.0, &[]), row("LineTo", 5.0, 1.0, &[])])]);
    /// The review's M10: a point is dropped from the leg between its neighbours **again and again** while it lies on the leg the new point makes (a `while`, not an `if`):
        let route =
            vec![row("MoveTo", 0.0, 0.0, &[]), row("LineTo", 5.0, 0.95e-6, &[]), row("LineTo", 7.0, -0.3e-6, &[]), row("LineTo", 10.0, 0.0, &[])];
        assert!(
            none(vec![row("MoveTo", 0.0, 0.0, &[]), row("ArcTo", 2.0, 0.0, &[]), row("Ellipse", 3.0, 0.0, &[])]).is_none(),
            "a row of another type"
        );
        assert!(
            none(vec![row("MoveTo", 0.0, 0.0, &[]), row("LineTo", 0.0, 0.0, &[]), row("LineTo", 5.0e-7, 0.0, &[])]).is_some(),
            "three that are one"
        );
        assert!(
            !same_corners(&corners, &[(0.0, 1.1e-6), (1.0, 0.0), (1.0, 2.0)]) && !same_corners(&corners, &[(1.1e-6, 0.0), (1.0, 0.0), (1.0, 2.0)])
        );
        for (value, places, text) in [
            (12000.0, 4, "12000"),
            (-2000.0, 4, "-2000"),
            (0.0, 4, "0"),
            (-0.0, 4, "0"),
            (-0.00001, 4, "0"),
            (10012.3456, 4, "10012.3456"),
            (10012.34564, 4, "10012.3456"),
            (10012.34566, 4, "10012.3457"),
            (0.5, 4, "0.5"),
            (-0.25, 4, "-0.25"),
            (100.0, 4, "100"),
            (1.0e12, 4, "1000000000000"),
            (-1.0e12, 4, "-1000000000000"),
            // More places where they are asked for, and none where there are none.
            (100.00003, 5, "100.00003"),
            (100.00003, 4, "100"),
            (-0.000004, 5, "0"),
            (0.1234567, 10, "0.1234567"),
            (2.0, 0, "2"),
            (2.6, 0, "3"),
        ] {
        for (before, value, text) in [
            ("M 1", 2.0, " 2"),
            ("M 1.", 2.0, " 2"),
            ("M", 2.0, "2"),
            ("M ", 2.0, "2"),
            ("M,", 2.0, "2"),
            ("M1", -2.0, "-2"),
            ("M1", -0.00001, " 0"),
            ("", 5.0, "5"),
        ] {
        for (text, places) in [
            ("10000", 0),
            ("0.5", 1),
            ("0.00003", 5),
            ("-12.34", 2),
            ("5e-6", 6),
            ("2.5e1", 0),
            ("2.5e0", 1),
            ("2.5E-3", 4),
            ("1e+2", 0),
            ("1.5e+1", 0),
            (".25", 2),
            ("1.", 0),
            ("0.0000000001", 10),
            ("0.00000000001", 10),
            ("1e-400", 10),
            ("1e-99999999999999999999", 0),
            ("", 0),
        ] {
        let cases = [
            // LibreOffice's own form: the first absolute move, then relative steps.
            ("M 4000 10000 v 2000 h 5000 v -6000 h 2000 v 1000", 2000.0, "M 4000 12000 v 2000 h 5000 v -6000 h 2000 v 1000"),
            ("M 4000 10000 v 2000 h 5000 v -6000 h 2000 v 1000", -3000.0, "M 4000 7000 v 2000 h 5000 v -6000 h 2000 v 1000"),
            ("M 4000 10000 v 2000", 0.0, "M 4000 10000 v 2000"),
            // Absolute points: every y.
            ("M 1 2 L 3 4 L 5 6", 10.0, "M 1 12 L 3 14 L 5 16"),
            ("M 1 2 H 3 V 4 H 5 V 6", 10.0, "M 1 12 H 3 V 14 H 5 V 16"),
            ("M 1 2 C 3 4 5 6 7 8", 10.0, "M 1 12 C 3 14 5 16 7 18"),
            ("M 1 2 S 3 4 5 6", 10.0, "M 1 12 S 3 14 5 16"),
            ("M 1 2 Q 3 4 5 6", 10.0, "M 1 12 Q 3 14 5 16"),
            ("M 1 2 T 3 4", 10.0, "M 1 12 T 3 14"),
            // An arc: radii, turn and flags stay, the end's y moves.
            ("M 1 2 A 3 4 5 1 0 6 7", 10.0, "M 1 12 A 3 4 5 1 0 6 17"),
            ("M 1 2 A 3 4 5 10 6 7", 10.0, "M 1 12 A 3 4 5 10 6 17"),
            // Relative commands move with the pen.
            (
                "M 1 2 l 3 4 c 1 2 3 4 5 6 s 1 2 3 4 q 1 2 3 4 t 5 6 a 1 2 3 0 1 4 5 h 1 v 2 z",
                10.0,
                "M 1 12 l 3 4 c 1 2 3 4 5 6 s 1 2 3 4 q 1 2 3 4 t 5 6 a 1 2 3 0 1 4 5 h 1 v 2 z",
            ),
            // The first move is absolute whatever its case; the pairs after a lower-case move are relative lines, after an upper-case one absolute lines.
            ("m 1 2 3 4 5 6", 10.0, "m 1 12 3 4 5 6"),
            ("M 1 2 3 4 5 6", 10.0, "M 1 12 3 14 5 16"),
            ("M 1 2 L 3 4 5 6", 10.0, "M 1 12 L 3 14 5 16"),
            ("M 1 2 l 3 4 5 6", 10.0, "M 1 12 l 3 4 5 6"),
            // A later move is as its case says; a close takes the pen back to the start, and a relative step after it is relative to that.
            ("M 1 2 L 3 4 Z m 5 6 l 7 8 M 9 10", 10.0, "M 1 12 L 3 14 Z m 5 6 l 7 8 M 9 20"),
            // Separators, signs and numbers that run together are kept, and a number that moves is set apart from its neighbours.
            ("M1,2L3-4 5-6", 10.0, "M1,12L3 6 5 4"),
            // A number that goes negative and follows a digit is not set apart: its sign does that (the clause of `shifted` that leaves out the space before a `-`).
            ("M1-2L3-4", -10.0, "M1-12L3-14"),
            ("M 1 2 L 3 -4", 10.0, "M 1 12 L 3 6"),
            ("M 1 2 L 3 -4", 4.0, "M 1 6 L 3 0"),
            ("M .5.5 L 1.5.5", 10.0, "M .5 10.5 L 1.5 10.5"),
            ("M 1 2.5 .5 .5", 10.0, "M 1 12.5 .5 10.5"),
            ("M 1 2.5.5.5", 10.0, "M 1 12.5 .5 10.5"),
            ("  M\t1\n2  ", 10.0, "  M\t1\n12  "),
            ("M 1e1 2e1 L +3 +4", 10.0, "M 1e1 30 L +3 14"),
            ("M 1 2E0", 10.0, "M 1 12"),
            ("M 1e+1 2E-1 L 3.5e+1 4e-0", 10.0, "M 1e+1 10.2 L 3.5e+1 14"),
            // (ruling (a)) A path the reader reads that begins with no move starts at the origin: a move to (0, by) is put in front, and every absolute `y`
            // moves with it, so the path moves exactly. The move is not put in where nothing moves.
            ("L 4000 10000 v 2000", 10.0, "M 0 10 L 4000 10010 v 2000"),
            ("l 4000 10000 v 2000", 2000.0, "M 0 2000 l 4000 10000 v 2000"),
            ("H 5 V 9", 10.0, "M 0 10 H 5 V 19"),
            ("C 1 2 3 4 5 6", 10.0, "M 0 10 C 1 12 3 14 5 16"),
            ("A 3 4 5 1 0 6 7", 10.0, "M 0 10 A 3 4 5 1 0 6 17"),
            ("  L 1 2", 10.0, "M 0 10  L 1 12"),
            ("L1,2", -10.0, "M 0 -10 L1,-8"),
            ("Z", 10.0, "M 0 10 Z"),
            ("z M 1 2", 10.0, "M 0 10 z M 1 12"),
            ("ZZZ", 10.0, "M 0 10 ZZZ"),
            ("L 1 2", 0.0, "L 1 2"),
            ("L 1 2", 0.00004, "L 1 2"),
            // (ruling (b)) Fractions to four places, or to the places the number had when it had more (up to ten): a shift must not turn two equal points into two that are
            // not, which draws an arc between them as a near-full circle.
            ("M 0 0 l 1 0.00003 A 5 5 0 1 1 1 0.00003", 100.0, "M 0 100 l 1 0.00003 A 5 5 0 1 1 1 100.00003"),
            ("M 0 0.00001", 0.5, "M 0 0.50001"),
            ("M 0 5e-6", 1.0, "M 0 1.000005"),
            ("M 0 2E+1", 1.0, "M 0 21"),
            ("M 0 1.23456789012345", 1.0, "M 0 2.2345678901"),
            ("M 0 0.0000000000001", 1.0, "M 0 1"),
            ("M 4000 10000", 12.3456, "M 4000 10012.3456"),
            ("M 4000 10012.3456", -12.3456, "M 4000 10000"),
            ("M 0 0", 0.00004, "M 0 0"),
            ("M 0 0", 0.00006, "M 0 0.0001"),
            // Nothing to move.
            ("", 10.0, ""),
            ("   ", 10.0, "   "),
        ];
        for (path, by, expected) in cases {
    /// The cost of a shift against the reader's own pass over the same path (`shifted` was about five times the reader, with two allocations for each
    /// number that moved). A timing, so it is no part of the suite: run by hand (`cargo test -p diacraft-odg --release -- --ignored --nocapture the_shift_costs`) and read.
    #[test]
    #[ignore = "a timing, read by hand"]
        let time = |what: &dyn Fn() -> usize| {
            let started = std::time::Instant::now();
            let mut sum = 0;
            for _ in 0..30 {
                sum += what();
            }
            (started.elapsed(), sum)
        };
        let (reader, a) = time(&|| reader_rows(&path).map_or(0, |rows| rows.len()));
        let (shift, b) = time(&|| shifted(&path, 12.5).map_or(0, |text| text.len()));
        eprintln!("the reader {reader:?}, the shift {shift:?}: {:.2} times ({a} rows, {b} bytes)", shift.as_secs_f64() / reader.as_secs_f64());
}
