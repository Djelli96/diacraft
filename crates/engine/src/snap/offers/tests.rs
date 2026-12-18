use std::f64::consts::FRAC_1_SQRT_2;

use super::*;

const ZOOM: f64 = 96.0;

fn line(shape: u32, from: (f64, f64), way: (f64, f64), both: bool) -> Offer {
    let way = Vec2::new(way.0, way.1);
    Offer { form: Form::Line { from: from.into(), way: way / way.hypot(), both }, kind: Kind::Extension(Extension::Linear), shape }
}

fn spot(shape: u32, at: (f64, f64)) -> Offer {
    Offer { form: Form::Place(at.into()), kind: Kind::Extension(Extension::SegmentEnd), shape }
}

fn circle(shape: u32, centre: (f64, f64), radius: f64) -> Offer {
    let form = Form::Round { round: Round::circle(centre.into(), radius), from: 0.0, way: 1.0 };
    Offer { form, kind: Kind::Extension(Extension::Curved), shape }
}

/// What the library found: a hit on the line at `line` of an axis, of a kind of target.
fn hit(target: Target, axis: Axis, line: f64) -> Hit {
    Hit { target, axis: Some(axis), line, shape: None, ..bare() }
}

fn found(at: (f64, f64), hits: Vec<Hit>) -> Snapped {
    let mut out = Snapped::default();
    for h in &hits {
        match h.axis {
            Some(Axis::X) => out.dx = h.line - at.0,
            Some(Axis::Y) => out.dy = h.line - at.1,
            None => {}
        }
    }
    out.hits = hits;
    out
}

fn settled(at: (f64, f64), lock: Option<Axis>, offers: &[Offer], hits: Vec<Hit>) -> ((f64, f64), Snapped) {
    let mut out = found(at, hits);
    settle(&Asked { at: at.into(), lock, zoom: ZOOM, strength: Strength::default(), offers, stubs: 0, crossings: &[] }, &mut out);
    ((at.0 + out.dx, at.1 + out.dy), out)
}

fn near(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < 1.0e-9 && (a.1 - b.1).abs() < 1.0e-9
}

#[test]
fn a_place_goes_square_to_a_line_within_reach_and_not_past_it() {
    let diagonal = [line(7, (1.0, 1.0), (1.0, 1.0), false)];
    let (at, out) = settled((3.05, 2.95), None, &diagonal, Vec::new());
    assert!(near(at, (3.0, 3.0)), "{at:?}");
    let [h] = out.hits.as_slice() else { panic!("{:?}", out.hits) };
    assert_eq!((h.target, h.axis, h.shape), (Target::Extension, None, Some(7)));
    // The normal of y = x is at 135 degrees, and the line runs through the origin.
    assert!((h.normal.unwrap().to_degrees() - 135.0).abs() < 1.0e-9 && h.line.abs() < 1.0e-9, "{h:?}");
    // 13 pixels at 96 to an inch are 0.1354 inch.
    let off = |d: f64| settled((3.0 + d * FRAC_1_SQRT_2, 3.0 - d * FRAC_1_SQRT_2), None, &diagonal, Vec::new()).1.hits.len();
    assert_eq!((off(0.135), off(0.136)), (1, 0));
    // A line that runs one way pulls nothing behind its start; one that runs both ways does.
    assert!(settled((0.5, 0.52), None, &diagonal, Vec::new()).1.hits.is_empty());
    assert_eq!(settled((0.5, 0.52), None, &[line(7, (1.0, 1.0), (1.0, 1.0), true)], Vec::new()).1.hits.len(), 1);
}

#[test]
fn two_lines_that_cross_within_reach_put_the_place_where_they_meet() {
    let offers = [line(1, (0.0, 0.0), (1.0, 1.0), true), line(2, (0.0, 4.0), (1.0, -1.0), true)];
    let (at, out) = settled((2.04, 2.03), None, &offers, Vec::new());
    assert!(near(at, (2.0, 2.0)) && out.hits.len() == 2, "{at:?}");
    // Nearly one direction: they meet nowhere near, and the nearer is followed alone.
    let offers = [line(1, (0.0, 0.0), (1.0, 0.0), true), line(2, (0.0, 0.05), (1.0, 0.001), true)];
    let (at, out) = settled((2.0, 0.01), None, &offers, Vec::new());
    assert!(near(at, (2.0, 0.0)) && out.hits.len() == 1, "{at:?}");
}

#[test]
fn a_line_is_weighed_with_what_the_library_found_by_the_order_of_the_kinds() {
    let slanted = [line(1, (0.0, 0.0), (1.0, 1.0), true)];
    // A guide is stronger and stays, and the place goes where the line crosses it.
    let (at, out) = settled((2.05, 2.0), None, &slanted, vec![hit(Target::Guide, Axis::X, 2.02)]);
    assert!(near(at, (2.02, 2.02)), "{at:?}");
    assert_eq!(out.hits.iter().map(|h| h.target).collect::<Vec<_>>(), [Target::Guide, Target::Extension]);
    // An alignment is as strong, and the two are crossed; the grid has no part in a slanted line, which keeps the place with it alone.
    let both = vec![hit(Target::Alignment, Axis::X, 2.03), hit(Target::Grid, Axis::Y, 2.01)];
    let (at, out) = settled((2.05, 2.0), None, &slanted, both);
    assert!(near(at, (2.03, 2.03)), "{at:?}");
    assert_eq!(out.hits.iter().map(|h| h.target).collect::<Vec<_>>(), [Target::Alignment, Target::Extension]);
    let steps = vec![hit(Target::Ruler, Axis::X, 2.06), hit(Target::Grid, Axis::Y, 2.01)];
    let (at, out) = settled((2.05, 2.0), None, &slanted, steps);
    assert!(near(at, (2.025, 2.025)) && out.hits.len() == 1, "{at:?}");
    // An upright line is as an alignment: the grid pulls the place along it, and of two lines of one direction the nearer holds it.
    let upright = [line(1, (2.1, 0.0), (0.0, 1.0), true)];
    let grid = hit(Target::Grid, Axis::Y, 2.01);
    let (at, out) = settled((2.05, 2.0), None, &upright, vec![hit(Target::Grid, Axis::X, 2.03), grid]);
    assert!(near(at, (2.1, 2.01)), "{at:?}");
    assert_eq!(out.hits.iter().map(|h| (h.target, h.axis)).collect::<Vec<_>>(), [(Target::Extension, Some(Axis::X)), (Target::Grid, Some(Axis::Y))]);
    assert_eq!(out.hits.first().and_then(|h| h.extension), Some(Extension::Linear));
    assert!(near(settled((2.05, 2.0), None, &upright, vec![hit(Target::Alignment, Axis::X, 2.03), grid]).0, (2.03, 2.01)));
    assert!(near(settled((2.05, 2.0), None, &upright, vec![hit(Target::Alignment, Axis::X, 1.96), grid]).0, (2.1, 2.01)));
}

#[test]
fn an_extension_point_ranks_as_a_vertex_and_a_line_takes_no_place_from_an_outline() {
    let on = |target: Target| Hit { target, at: Some((2.0, 2.0)), line: 2.0, shape: Some(5), ..bare() };
    let at = |target: Target, offers: &[Offer]| {
        let mut out = Snapped { dx: -0.05, dy: 0.0, hits: vec![on(target)], ..Snapped::default() };
        let asked = Asked { at: (2.05, 2.0).into(), lock: None, zoom: ZOOM, strength: Strength::default(), offers, stubs: 0, crossings: &[] };
        settle(&asked, &mut out);
        out.hits.first().map(|h| h.target)
    };
    let end = [spot(1, (2.08, 2.0))];
    assert_eq!(at(Target::ConnectionPoint, &end), Some(Target::ConnectionPoint));
    assert_eq!(at(Target::Vertex, &end), Some(Target::ExtensionPoint), "as strong, and nearer");
    assert_eq!(at(Target::Vertex, &[spot(1, (2.11, 2.0))]), Some(Target::Vertex), "as strong, and farther");
    assert_eq!(at(Target::Handle, &end), Some(Target::ExtensionPoint));
    assert_eq!(at(Target::Outline, &end), Some(Target::ExtensionPoint));
    assert_eq!(at(Target::Outline, &[line(1, (2.06, 0.0), (0.0, 1.0), true)]), Some(Target::Outline), "a line does not take a place from an outline");
}

#[test]
fn a_curve_pulls_to_its_nearest_place_and_to_where_a_line_crosses_it() {
    let offers = [circle(3, (0.0, 0.0), 2.0)];
    let (at, out) = settled((1.5, 1.4), None, &offers, Vec::new());
    assert!((at.0.hypot(at.1) - 2.0).abs() < 1.0e-9 && (at.0 / at.1 - 1.5 / 1.4).abs() < 1.0e-6, "{at:?}");
    assert_eq!(out.hits.first().and_then(|h| h.at), Some(at));
    let (at, _) = settled((1.05, 1.75), None, &offers, vec![hit(Target::Alignment, Axis::X, 1.0)]);
    assert!(near(at, (1.0, 3.0_f64.sqrt())), "{at:?}");
}

/// The pointer that goes along a curve is on its tangent at every place, and is not held to the curve by it: the tangent pulls once the pointer has left along it.
#[test]
fn a_tangent_pulls_no_place_to_where_it_touches_the_curve() {
    let tangent = [Offer { kind: Kind::Extension(Extension::Tangent), ..line(3, (2.0, 2.0), (0.0, 1.0), true) }];
    assert!(settled((2.05, 2.0), None, &tangent, Vec::new()).1.hits.is_empty());
    assert!(settled((2.05, 2.015), None, &tangent, Vec::new()).1.hits.is_empty());
    let (at, out) = settled((2.05, 2.1), None, &tangent, Vec::new());
    assert!(near(at, (2.0, 2.1)) && out.hits.first().and_then(|h| h.extension) == Some(Extension::Tangent), "{at:?}");
}

#[test]
fn a_place_held_to_an_axis_meets_a_line_on_the_way_it_travels() {
    let offers = [line(1, (0.0, 0.0), (1.0, 1.0), true), spot(2, (2.1, 2.05)), spot(2, (2.06, 2.0))];
    let (at, out) = settled((1.95, 2.0), Some(Axis::X), &offers[..2], Vec::new());
    assert!(near(at, (2.0, 2.0)) && out.hits.len() == 1, "{at:?}: the place off its way is not met");
    let (at, _) = settled((1.95, 2.0), Some(Axis::X), &offers, Vec::new());
    assert!(near(at, (2.06, 2.0)), "{at:?}: the one on it is");
}

/// What is drawn runs from where the line starts to the place, and the other lines of the newest source show as stubs.
#[test]
fn a_line_followed_is_drawn_to_the_place_and_the_others_of_the_newest_source_as_stubs() {
    let offers = [line(1, (0.0, 0.0), (1.0, 0.0), false), line(1, (0.0, 0.0), (0.0, 1.0), true), line(2, (9.0, 9.0), (1.0, 0.0), true)];
    let mut out = Snapped::default();
    settle(
        &Asked { at: (3.0, 0.05).into(), lock: None, zoom: 100.0, strength: Strength::default(), offers: &offers, stubs: 2, crossings: &[] },
        &mut out,
    );
    let drawn: Vec<(Vec<P>, u32, bool)> = out
        .marks
        .iter()
        .filter_map(|m| if let SnapMark::Extension { points, shape, hit, .. } = m { Some((points.clone(), *shape, *hit)) } else { None })
        .collect();
    assert_eq!(drawn, [(vec![(0.0, 0.0), (3.0, 0.0)], 1, true), (vec![(0.0, -0.6), (0.0, 0.6)], 1, false)], "60 pixels at 100 to an inch");
}

/// The line drawn of a curve runs from its start the way it goes on, stands off it by less than a pixel, and has a bounded number of pieces at any zoom.
#[test]
fn a_curve_is_drawn_from_its_start_the_way_it_goes_on() {
    let round = Round::circle(Point::ORIGIN, 2.0);
    for (way, quarter) in [(1.0, (0.0, 2.0)), (-1.0, (0.0, -2.0))] {
        let drawn = Form::Round { round, from: 0.0, way }.drawn(quarter.into(), ZOOM);
        let (first, last) = (drawn[0], drawn[drawn.len() - 1]);
        assert!(near(first, (2.0, 0.0)) && (last.0 - quarter.0).abs() < 1.0e-6 && (last.1 - quarter.1).abs() < 1.0e-6, "{first:?} {last:?}");
        assert!(drawn.iter().all(|p| p.1 * quarter.1 >= -1.0e-9), "the short way round");
        let middles = drawn.windows(2).map(|w| ((w[0].0 + w[1].0) / 2.0).hypot((w[0].1 + w[1].1) / 2.0));
        assert!(middles.into_iter().all(|r| (2.0 - r) * ZOOM < 0.3), "each piece is on the curve to a fraction of a pixel");
    }
    let huge = Form::Round { round, from: 0.0, way: 1.0 }.drawn(Point::new(-2.0, 0.0), 1.0e9);
    assert!(huge.len() <= 1_441, "{}", huge.len());
    let start = Form::Round { round, from: 0.0, way: 1.0 }.drawn(Point::new(2.0, 0.0), ZOOM);
    let last = start[start.len() - 1];
    assert!((last.1 - 2.0 * (60.0 / ZOOM / 2.0_f64).sin()).abs() < 1.0e-9, "a stub and not a whole turn: {last:?}");
}

#[test]
fn a_crossing_with_an_outline_is_found_near_the_place_and_costs_the_pieces_looked_at() {
    let mut square = BezPath::new();
    square.move_to((5.0, 0.0));
    for p in [(7.0, 0.0), (7.0, 4.0), (5.0, 4.0), (5.0, 0.0)] {
        square.line_to(p);
    }
    let paths = vec![square];
    let outlines = [(1_u32, &paths), (2, &paths)];
    let offers = [line(1, (0.0, 2.0), (1.0, 0.0), false)];
    let asked =
        |at: (f64, f64)| Asked { at: at.into(), lock: None, zoom: ZOOM, strength: Strength::default(), offers: &offers, stubs: 0, crossings: &[] };
    let mut left = 100;
    assert_eq!(crossings(&asked((5.05, 2.04)), &outlines, &mut left), [(Point::new(5.0, 2.0), 2)], "the line's own shape is not crossed");
    assert_eq!(left, 96, "the four sides of the other one");
    assert!(crossings(&asked((6.0, 2.0)), &outlines, &mut left).is_empty(), "no side is near");
    let mut none = 2;
    crossings(&asked((5.05, 2.04)), &outlines, &mut none);
    assert_eq!(none, 0, "and none is looked at past what is left");
}
