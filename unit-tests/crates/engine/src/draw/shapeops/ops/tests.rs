use super::*;
use crate::draw::shapeops::rows;

fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> BezPath {
    let mut p = BezPath::new();
    p.move_to((x0, y0));
    p.line_to((x1, y0));
    p.line_to((x1, y1));
    p.line_to((x0, y1));
    p.close_path();
    p
}

fn line(x0: f64, y0: f64, x1: f64, y1: f64) -> BezPath {
    let mut p = BezPath::new();
    p.move_to((x0, y0));
    p.line_to((x1, y1));
    p
}

fn area_of(path: &BezPath) -> f64 {
    rows::clean(path).iter().map(rows::Loop::area).sum()
}

#[test]
fn two_overlapping_squares_unite_to_the_outline_of_both() {
    let u = union(&[rect(1.0, 1.0, 3.0, 3.0), rect(2.0, 2.0, 4.0, 4.0)]).unwrap();
    let loops = rows::clean(&u);
    assert_eq!(loops.len(), 1);
    assert_eq!(loops[0].nodes.len(), 8, "The eight corners");
    assert!((area_of(&u) - 7.0).abs() < 1e-9);
}

#[test]
fn a_ring_of_four_bars_unites_to_a_square_and_the_hole_it_encloses() {
    let bars = [rect(0.0, 0.0, 3.0, 1.0), rect(0.0, 2.0, 3.0, 3.0), rect(0.0, 0.0, 1.0, 3.0), rect(2.0, 0.0, 3.0, 3.0)];
    let u = union(&bars).unwrap();
    let loops = rows::clean(&u);
    assert_eq!(loops.len(), 2);
    assert!(
        (loops[0].area() - 9.0).abs() < 1e-9 && (loops[1].area() + 1.0).abs() < 1e-9,
        "{:?}",
        loops.iter().map(rows::Loop::area).collect::<Vec<_>>()
    );
}

#[test]
fn three_squares_intersect_in_the_area_all_of_them_cover() {
    let i = intersect(&[rect(1.0, 1.0, 3.0, 3.0), rect(2.0, 2.0, 4.0, 4.0), rect(2.5, 0.0, 5.0, 5.0)]).unwrap();
    assert!((area_of(&i) - 0.5).abs() < 1e-9, "0.5, and not the 4 that any two cover");
}

#[test]
fn disjoint_shapes_intersect_in_nothing() {
    let i = intersect(&[rect(0.0, 0.0, 1.0, 1.0), rect(2.0, 2.0, 3.0, 3.0)]).unwrap();
    assert!(rows::clean(&i).is_empty());
}

#[test]
fn subtract_takes_away_every_other_shape_and_keeps_the_hole() {
    let s = subtract(&rect(0.0, 0.0, 4.0, 4.0), &[rect(1.0, 1.0, 2.0, 2.0), rect(3.0, 3.0, 5.0, 5.0)]).unwrap();
    let loops = rows::clean(&s);
    assert_eq!(loops.len(), 2, "The outline and the hole");
    assert!((area_of(&s) - 14.0).abs() < 1e-9);
    let nothing = subtract(&rect(1.0, 1.0, 2.0, 2.0), &[rect(0.0, 0.0, 4.0, 4.0)]).unwrap();
    assert!(rows::clean(&nothing).is_empty(), "Nothing of B is left");
}

#[test]
fn two_overlapping_squares_fragment_in_three_faces_ordered_by_top_then_left() {
    let faces = fragment(&[rect(1.0, 1.0, 3.0, 3.0), rect(2.0, 2.0, 4.0, 4.0)], &[]).unwrap();
    assert_eq!(faces.len(), 3);
    let boxes: Vec<(f64, f64, f64)> = faces.iter().map(|f| (f.bounding_box().y1, f.bounding_box().x0, area_of(f))).collect();
    assert!((boxes[0].0 - 4.0).abs() < 1e-9 && (boxes[0].2 - 3.0).abs() < 1e-9, "B less A first: {boxes:?}");
    assert!((boxes[1].0 - 3.0).abs() < 1e-9 && (boxes[1].1 - 1.0).abs() < 1e-9, "A less B second: {boxes:?}");
    assert!((boxes[2].1 - 2.0).abs() < 1e-9 && (boxes[2].2 - 1.0).abs() < 1e-9, "the overlap last: {boxes:?}");
}

#[test]
fn a_cutting_line_splits_a_face_and_leaves_nothing_of_itself() {
    let faces = fragment(&[rect(0.0, 0.0, 4.0, 2.0)], &[line(2.0, -1.0, 2.0, 3.0)]).unwrap();
    assert_eq!(faces.len(), 2);
    assert!(faces.iter().all(|f| (area_of(f) - 4.0).abs() < 1e-9));
    assert!(faces[0].bounding_box().x0 < faces[1].bounding_box().x0, "leftmost first");
}

#[test]
fn a_closed_cutting_path_cuts_and_is_not_a_shape_of_its_own() {
    // A square drawn with NoFill 1 across the middle of a bigger one: it cuts a face out of it and fills nothing.
    let faces = fragment(&[rect(0.0, 0.0, 4.0, 4.0)], &[rect(1.0, 1.0, 3.0, 3.0)]).unwrap();
    assert_eq!(faces.len(), 2, "the inside and the frame round it");
    let total: f64 = faces.iter().map(area_of).sum();
    assert!((total - 16.0).abs() < 1e-9, "{total}");
}

#[test]
fn open_pieces_split_a_ring_and_keep_an_open_path_whole() {
    assert_eq!(open_pieces(&line(0.0, 0.0, 1.0, 1.0)).len(), 1);
    let pieces = open_pieces(&rect(0.0, 0.0, 1.0, 1.0));
    assert_eq!(pieces.len(), 2);
    for piece in &pieces {
        let (first, last) = (piece.segments().next().unwrap().start(), piece.segments().last().unwrap().end());
        assert!(first.distance(last) > 0.1, "no piece ends where it starts");
    }
    let mut loop_of_one_cubic = BezPath::new();
    loop_of_one_cubic.move_to((0.0, 0.0));
    loop_of_one_cubic.curve_to((2.0, 2.0), (-2.0, 2.0), (0.0, 0.0));
    assert_eq!(open_pieces(&loop_of_one_cubic).len(), 2);
}

#[test]
fn each_refusal_of_the_library_is_said_in_its_own_words() {
    for (error, words) in [
        (PathOpsError::TooComplex, "too many path elements"),
        (PathOpsError::Degenerate, "too degenerate"),
        (PathOpsError::NonFinite, "not finite"),
        (PathOpsError::OpenPath, "could not be closed"),
    ] {
        let problem = refusal(error);
        assert!(!problem.bad_params && problem.message.contains(words), "{error:?}: {problem:?}");
    }
}

#[test]
fn a_number_that_is_not_finite_is_refused_in_words() {
    let mut bad = rect(0.0, 0.0, 1.0, 1.0);
    bad.line_to((f64::NAN, 2.0));
    let error = union(&[bad, rect(0.0, 0.0, 1.0, 1.0)]).unwrap_err();
    assert!(!error.bad_params && error.message.contains("not finite"), "{error:?}");
}

#[test]
fn stacked_copies_unite_and_intersect_to_the_shape_itself() {
    let a = rect(0.0, 0.0, 2.0, 2.0);
    let u = union(&[a.clone(), a.clone()]).unwrap();
    let i = intersect(&[a.clone(), a]).unwrap();
    assert!((area_of(&u) - 4.0).abs() < 1e-9 && (area_of(&i) - 4.0).abs() < 1e-9, "Neither gives nothing nor twice the area");
}

#[test]
fn faces_are_ordered_by_the_top_of_their_boxes_then_their_left_sides_and_sides_a_rounding_apart_tie() {
    let faces = vec![
        rect(0.0, 0.0, 1.0, 1.0),
        rect(5.0, 5.0, 6.0, 6.0),
        rect(2.0, 5.0, 3.0, 6.0),
        rect(1.0, 3.0, 2.0, 4.0),
        // The top a ten-billionth above 6 ties with the others at 6: it is ordered by its left side, 4.
        rect(4.0, 5.0, 4.5, 6.0 + 1.0e-10),
    ];
    let order: Vec<(f64, f64)> = in_order(faces).iter().map(|f| (f.bounding_box().x0, f.bounding_box().y0)).collect();
    assert_eq!(order, [(2.0, 5.0), (4.0, 5.0), (5.0, 5.0), (1.0, 3.0), (0.0, 0.0)]);
}

fn polygon(points: &[(f64, f64)]) -> BezPath {
    let mut p = BezPath::new();
    for (i, point) in points.iter().enumerate() {
        if i == 0 {
            p.move_to(*point);
        } else {
            p.line_to(*point);
        }
    }
    p.close_path();
    p
}

#[test]
fn a_path_that_lies_along_one_line_may_cover_no_area_and_any_other_may() {
    assert!(!may_cover_area(&BezPath::new()), "nothing");
    assert!(!may_cover_area(&line(0.0, 0.0, 1.0, 1.0)), "a line");
    let mut there_and_back = line(0.0, 0.0, 3.0, 1.0);
    there_and_back.line_to((0.0, 0.0));
    there_and_back.close_path();
    assert!(!may_cover_area(&there_and_back), "a line there and back");
    assert!(!may_cover_area(&polygon(&[(2.0, 2.0)])), "a point");
    assert!(!may_cover_area(&polygon(&[(0.0, 0.0), (1.0, 1.0), (2.0, 2.0), (5.0, 5.0)])), "a run along one line");
    assert!(!may_cover_area(&polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, 0.000_005)])), "thinner than the length two points are one at");
    assert!(may_cover_area(&rect(0.0, 0.0, 1.0, 1.0)), "a square");
    assert!(may_cover_area(&polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, 0.1)])), "a triangle");
    assert!(
        may_cover_area(&polygon(&[(0.0, 0.0), (1000.0, 0.0), (1000.0, 0.0001)])),
        "a thin one that is wider than the length two points are one at"
    );
}

#[test]
fn the_thickness_is_the_distance_from_the_line_through_the_farthest_point_and_not_the_cross_product_of_it() {
    // The third point is 0.9E-5 from the diagonal (a shift of 0.9E-5 * sqrt 2 straight down from its end), so the ring is flat, and 1.1E-5 from it, so it is not.
    let across = std::f64::consts::SQRT_2;
    assert!(!may_cover_area(&polygon(&[(0.0, 0.0), (100.0, 100.0), (100.0, 100.0 - 0.9e-5 * across)])), "0.9E-5 from the line");
    assert!(may_cover_area(&polygon(&[(0.0, 0.0), (100.0, 100.0), (100.0, 100.0 - 1.1e-5 * across)])), "1.1E-5 from the line");
    // And whichever side of the first point the others are, the reach is the distance from it: a ring that is not at the origin is judged as one that is.
    assert!(!may_cover_area(&polygon(&[(7.0, 7.0), (107.0, 107.0), (107.0, 107.0 - 0.9e-5 * across)])));
    assert!(may_cover_area(&polygon(&[(-7.0, 7.0), (-107.0, 107.0), (-107.0, 107.0 - 1.1e-5 * across)])));
}

#[test]
fn a_flat_ring_out_near_the_largest_number_is_flat_and_the_reach_is_measured_from_its_first_point() {
    // Measured from the first point the reach is 1E307, finite; measured from the origin (a sum of the coordinates) it would overflow.
    assert!(!may_cover_area(&line(1.5e308, 1.5e308, 1.6e308, 1.6e308)));
    assert!(!may_cover_area(&line(1.5e308, 0.0, 1.6e308, 0.0)));
    assert!(!may_cover_area(&line(0.0, 1.5e308, 0.0, 1.6e308)));
}

#[test]
fn a_ring_that_crosses_itself_so_that_its_signed_area_is_nothing_may_still_cover_area() {
    // A bowtie: two triangles of equal area turned opposite ways, whose signed areas cancel and whose odd-crossings area is two thirds.
    assert!(may_cover_area(&polygon(&[(0.0, 0.0), (2.0, 2.0), (2.0, 0.0), (0.0, 2.0)])));
}

#[test]
fn a_curved_ring_whose_ends_lie_along_a_line_but_whose_controls_do_not_may_cover_area() {
    let mut lens = BezPath::new();
    lens.move_to((0.0, 0.0));
    lens.curve_to((1.0, 2.0), (3.0, 2.0), (4.0, 0.0));
    lens.curve_to((3.0, -2.0), (1.0, -2.0), (0.0, 0.0));
    lens.close_path();
    assert!(may_cover_area(&lens));
    // The same with its controls on the line is flat.
    let mut flat = BezPath::new();
    flat.move_to((0.0, 0.0));
    flat.curve_to((1.0, 0.0), (3.0, 0.0), (4.0, 0.0));
    flat.curve_to((3.0, 0.0), (1.0, 0.0), (0.0, 0.0));
    flat.close_path();
    assert!(!may_cover_area(&flat));
}

#[test]
fn one_ring_among_flat_ones_is_enough_and_every_ring_is_looked_at() {
    let mut path = line(0.0, 0.0, 1.0, 1.0);
    for el in rect(5.0, 5.0, 6.0, 6.0).elements() {
        path.push(*el);
    }
    assert!(may_cover_area(&path), "the second ring is a square");
    let mut flat_after = rect(5.0, 5.0, 6.0, 6.0);
    for el in line(0.0, 0.0, 1.0, 1.0).elements() {
        flat_after.push(*el);
    }
    assert!(may_cover_area(&flat_after), "the first ring is a square");
}

#[test]
fn a_ring_far_out_or_huge_is_judged_by_its_own_shape_and_nothing_overflows() {
    assert!(may_cover_area(&rect(1.0e12, 1.0e12, 1.0e12 + 3.0, 1.0e12 + 3.0)), "a small square at 1E12");
    assert!(!may_cover_area(&line(1.0e12, 1.0e12, 1.0e12 + 3.0, 1.0e12 + 3.0)), "and a line there");
    assert!(may_cover_area(&rect(1.0e300, 1.0e300, 2.0e300, 2.0e300)), "a square of 1E300: the library says it is too degenerate, in words");
    assert!(!may_cover_area(&line(-1.0e300, 0.0, 1.0e300, 0.0)), "a line of 2E300 is flat");
    assert!(may_cover_area(&rect(-1.7e308, -1.7e308, 1.7e308, 1.7e308)), "a reach that overflows is not judged flat");
}
