use diacraft_geom::{Bound, GeomRow, build_row_draws, kurbo::Size};

use super::*;

fn walk(rows: &[GeomRow], rounding: f64) -> Walk {
    let draws = build_row_draws(rows, Size::new(1.0, 1.0), Bound::default()).unwrap();
    Walk::build(&draws.rows, rounding, |_| true).unwrap().unwrap()
}

fn mv(x: f64, y: f64) -> GeomRow {
    GeomRow::MoveTo { x, y }
}

fn ln(x: f64, y: f64) -> GeomRow {
    GeomRow::LineTo { x, y }
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

/// A move to (0, 0), lines to (4, 0) and (4, 3), `Rounding` 1: a corner cut from (3, 0) to (4, 1), length 6.41421, and travel
/// 0.8 at (4, 1.71716). Naive: an arc gives 6.57080, sharp corners 7.
#[test]
fn a_corner_is_cut_by_a_chord() {
    let w = walk(&[mv(0.0, 0.0), ln(4.0, 0.0), ln(4.0, 3.0)], 1.0);
    assert!(near(w.total, 3.0 + 2.0f64.sqrt() + 2.0), "{}", w.total);
    let at = w.place_at(0.8 * w.total, None).unwrap();
    assert!(near(at.point.x, 4.0) && (at.point.y - 1.71716).abs() < 1e-5, "{:?}", at.point);
    let sharp = walk(&[mv(0.0, 0.0), ln(4.0, 0.0), ln(4.0, 3.0)], 0.0);
    assert!(near(sharp.total, 7.0));
}

/// `Rounding` 5 on that path: each side cut by 1.5, half the shorter, length 6.12132, travel 0.8 at (4, 1.77574).
#[test]
fn a_cut_stops_at_half_the_shorter_side() {
    let w = walk(&[mv(0.0, 0.0), ln(4.0, 0.0), ln(4.0, 3.0)], 5.0);
    assert!((w.total - 6.12132).abs() < 1e-5, "{}", w.total);
    let at = w.place_at(0.8 * w.total, None).unwrap();
    assert!(near(at.point.x, 4.0) && (at.point.y - 1.77574).abs() < 1e-5, "{:?}", at.point);
}

/// The nearest place to (4, 0) is the chord's middle, 0.57795 of the way.
#[test]
fn the_nearest_place_to_a_cut_corner_is_the_middle_of_the_chord() {
    let w = walk(&[mv(0.0, 0.0), ln(4.0, 0.0), ln(4.0, 3.0)], 1.0);
    let c = w.nearest(Point::new(4.0, 0.0)).unwrap();
    assert!((c.along / w.total - 0.57795).abs() < 1e-5, "{}", c.along / w.total);
    assert!((c.distance - 0.5f64.sqrt()).abs() < 1e-9, "the chord is {} from the corner", c.distance);
}

/// A corner that touches a curve stays sharp, and so do the ends of an open run.
#[test]
fn a_corner_that_touches_a_curve_stays_sharp() {
    let w = walk(&[mv(0.0, 0.0), ln(2.0, 0.0), GeomRow::ArcTo { x: 4.0, y: 0.0, bow: 1.0 }], 1.0);
    let sharp = walk(&[mv(0.0, 0.0), ln(2.0, 0.0), GeomRow::ArcTo { x: 4.0, y: 0.0, bow: 1.0 }], 0.0);
    assert!(near(w.total, sharp.total));
    let open = walk(&[mv(0.0, 0.0), ln(4.0, 0.0)], 1.0);
    assert!(near(open.total, 4.0));
}

/// A closed run's closing corner rounds, so a rectangle loses four corners' worth.
#[test]
fn a_closed_run_rounds_its_closing_corner() {
    let rect = [mv(0.0, 0.0), ln(4.0, 0.0), ln(4.0, 2.0), ln(0.0, 2.0), ln(0.0, 0.0)];
    let w = walk(&rect, 0.5);
    let saved = 4.0 * (2.0 * 0.5 - 2.0f64.sqrt() * 0.5);
    assert!(near(w.total, 12.0 - saved), "{} against {}", w.total, 12.0 - saved);
}

/// At a join the place and the direction are of the row leaving it; at the very end, of the row arriving; the
/// segment is the earlier.
#[test]
fn a_join_belongs_to_the_row_leaving_it_for_a_place_and_the_earlier_for_a_segment() {
    let w = walk(&[mv(0.0, 0.0), ln(3.0, 0.0), ln(3.0, 5.0)], 0.0);
    let join = w.place_at(3.0, None).unwrap();
    assert!(near(join.tangent.y, 1.0) && near(join.point.x, 3.0), "{join:?}");
    let end = w.place_at(8.0, None).unwrap();
    assert!(near(end.tangent.y, 1.0) && near(end.point.y, 5.0));
    assert_eq!((w.segment_at(3.0), w.segment_at(0.0), w.segment_at(8.0), w.segments), (Some(1), Some(1), Some(2), 2));
}

/// A nearest place at the very start of a curve is 0 along it: kurbo's `arclen` of a quadratic whose three points coincide (the subsegment
/// from 0 to 0) is not a number, and `f64::min` then answers the piece's whole length.
#[test]
fn the_nearest_place_at_the_start_of_a_curve_is_no_way_along_it() {
    let quad = [mv(0.0, 0.0), GeomRow::RelQuadBezTo { x: 4.0, y: 0.0, c_x: 2.0, c_y: 2.0 }];
    let w = walk(&quad, 0.0);
    let c = w.nearest(Point::new(-1.0, 0.0)).unwrap();
    assert!(c.along.abs() < 1e-9, "the quad's start is {} along", c.along);
    assert!((c.distance - 1.0).abs() < 1e-9, "{}", c.distance);
    let cubic = [mv(0.0, 0.0), GeomRow::RelCubBezTo { x: 4.0, y: 0.0, c1_x: 1.0, c1_y: 2.0, c2_x: 3.0, c2_y: 2.0 }];
    let c = walk(&cubic, 0.0).nearest(Point::new(-1.0, 0.0)).unwrap();
    assert!(c.along.abs() < 1e-9, "the cubic's start is {} along", c.along);
}

/// A path of no length has no place, and its extent is a point.
#[test]
fn a_path_with_no_length_has_no_place() {
    let w = walk(&[mv(1.0, 1.0), ln(1.0, 1.0)], 0.0);
    assert!(w.total == 0.0 && w.place_at(0.0, None).is_none() && w.nearest(Point::new(0.0, 0.0)).is_none());
    assert_eq!(w.segments, 1, "a drawn row of no length is still a row");
}

/// Hostile: a rounding that is not a number, negative or infinite rounds nothing, and coordinates that overflow the length stop the walk.
#[test]
fn a_rounding_that_is_no_number_rounds_nothing_and_an_overflow_stops_the_walk() {
    for r in [f64::NAN, -1.0, f64::NEG_INFINITY, 0.0] {
        assert!(near(walk(&[mv(0.0, 0.0), ln(4.0, 0.0), ln(4.0, 3.0)], r).total, 7.0));
    }
    let no_splines = Bound { curve_work: 0, ..Bound::default() };
    let draws = build_row_draws(&[mv(-1e308, 0.0), ln(1e308, 0.0)], Size::new(1.0, 1.0), no_splines).unwrap();
    assert_eq!(Walk::build(&draws.rows, 0.0, |_| true).err(), Some(Stop::NotFinite));
    let draws = build_row_draws(&[mv(0.0, 0.0), ln(4.0, 0.0)], Size::new(1.0, 1.0), no_splines).unwrap();
    assert!(Walk::build(&draws.rows, 0.0, |_| false).unwrap().is_none(), "a spent budget stops it before the work");
}
