//! A stencil's `path` of several rings is filled as draw.io fills it, by its winding number (S-R60, M-STENCIL).
//! DiaCraft fills the sections of a shape together by odd crossings, so each ring is a section of its own.

use diacraft_mxfile::Read;
use diacraft_testkit::mxfile::encode;

use crate::model::mapping_vectors::shapes_model::{S, only, read_cells, vtx, warning};

const WHOLE: Ring = (0.0, 0.0, 100.0, 100.0, true);
const BAND: Ring = (15.0, 15.0, 85.0, 85.0, true);
const CORE: Ring = (30.0, 30.0, 70.0, 70.0, true);

const ROWS: [Row; 7] = [
    Row(&[WHOLE, (20.0, 20.0, 80.0, 80.0, false)], &[false, false], &[(10.0, 50.0)], &[(50.0, 50.0)], 0),
    Row(&[WHOLE, (20.0, 20.0, 80.0, 80.0, true)], &[false, true], &[(10.0, 50.0), (50.0, 50.0)], &[], 0),
    Row(&[WHOLE, back(BAND), CORE], &[false, false, false], &[(7.0, 50.0), (50.0, 50.0)], &[(22.0, 50.0)], 0),
    Row(&[WHOLE, BAND, back(CORE)], &[false, true, true], &[(7.0, 50.0), (22.0, 50.0), (50.0, 50.0)], &[], 0),
    Row(&[WHOLE, BAND, CORE], &[false, true, true], &[(7.0, 50.0), (22.0, 50.0), (50.0, 50.0)], &[], 0),
    Row(
        &[WHOLE, (10.0, 60.0, 40.0, 90.0, false), (60.0, 10.0, 90.0, 40.0, false)],
        &[false, false, false],
        &[(30.0, 30.0), (50.0, 50.0)],
        &[(25.0, 75.0), (75.0, 25.0)],
        0,
    ),
    // Two that cross leave their shared part unfilled, which draw.io fills.
    Row(&[(0.0, 0.0, 60.0, 60.0, true), (40.0, 40.0, 100.0, 100.0, true)], &[false, false], &[(20.0, 20.0), (80.0, 80.0)], &[(50.0, 50.0)], 1),
];

/// A row of V105: the rings, whether each section has `NoFill`, the points filled, those not filled, and the count of `drawio_stencil_overlap`.
struct Row(&'static [Ring], &'static [bool], &'static [(f64, f64)], &'static [(f64, f64)], u64);

/// A box of a stencil of 100 by 100, y down: its top left and bottom right corners, and whether it runs clockwise from the first.
type Ring = (f64, f64, f64, f64, bool);

/// `ring` run the other way round.
const fn back((x1, y1, x2, y2, clockwise): Ring) -> Ring {
    (x1, y1, x2, y2, !clockwise)
}

fn corners((x1, y1, x2, y2, clockwise): Ring) -> [(f64, f64); 4] {
    if clockwise { [(x1, y1), (x2, y1), (x2, y2), (x1, y2)] } else { [(x1, y1), (x1, y2), (x2, y2), (x2, y1)] }
}

fn path(rings: &[Ring], closed: bool) -> String {
    let mut out = String::from("<path>");
    for ring in rings {
        for (i, (x, y)) in corners(*ring).into_iter().enumerate() {
            let name = if i == 0 { "move" } else { "line" };
            out.push_str(&format!("<{name} x=\"{x}\" y=\"{y}\"/>"));
        }
        if closed {
            out.push_str("<close/>");
        }
    }
    out.push_str("</path>");
    out
}

fn read_shape_of(foreground: &str) -> Read {
    let xml = format!("<shape w=\"100\" h=\"100\"><foreground>{foreground}</foreground></shape>");
    read_cells(&vtx("s", "1", &format!("shape=stencil({});", encode(&xml)), 0.0, 0.0, 100.0, 100.0))
}

fn read_rings(rings: &[Ring]) -> Read {
    read_shape_of(&format!("{}<fillstroke/>", path(rings, true)))
}

/// Whether DiaCraft fills the point `(x, y)` of the stencil: odd crossings of all the filled sections, each section one polygon of all its rows.
fn filled(read: &Read, (x, y): (f64, f64)) -> bool {
    let p = (x / 100.0, y / 100.0);
    let mut odd = false;
    for section in S(&only(read)).geo().iter().filter(|g| !g.flag("NoFill")) {
        let points = section.draw();
        for (a, b) in points.iter().zip(points.iter().cycle().skip(1)) {
            if (a.1 > p.1) != (b.1 > p.1) && a.0 + (p.1 - a.1) / (b.1 - a.1) * (b.0 - a.0) > p.0 {
                odd = !odd;
            }
        }
    }
    odd
}

fn flags(read: &Read) -> Vec<(bool, bool)> {
    S(&only(read)).geo().iter().map(|g| (g.flag("NoFill"), g.flag("NoLine"))).collect()
}

#[test]
fn v105_each_ring_is_a_section_and_keeps_its_fill_as_the_winding_number_says() {
    for (n, Row(rings, no_fill, inside, outside, overlap)) in ROWS.iter().enumerate() {
        for closed in [true, false] {
            let read = read_shape_of(&format!("{}<fillstroke/>", path(rings, closed)));
            let expected: Vec<_> = no_fill.iter().map(|no| (*no, false)).collect();
            assert_eq!(flags(&read), expected, "row {n}, closed {closed}");
            assert!(inside.iter().all(|p| filled(&read, *p)), "row {n}, closed {closed}: not all filled");
            assert!(outside.iter().all(|p| !filled(&read, *p)), "row {n}, closed {closed}: filled outside");
            assert_eq!(warning(&read, "drawio_stencil_overlap").0, *overlap, "row {n}");
        }
    }
}

#[test]
fn v105_with_fill_alone_a_ring_that_keeps_no_fill_gives_no_section() {
    for (n, Row(rings, no_fill, inside, outside, _)) in ROWS.iter().enumerate() {
        let read = read_shape_of(&format!("{}<fill/>", path(rings, true)));
        assert_eq!(flags(&read), vec![(false, true); no_fill.iter().filter(|no| !**no).count()], "row {n}");
        assert!(inside.iter().all(|p| filled(&read, *p)) && outside.iter().all(|p| !filled(&read, *p)), "row {n}");
    }
}

#[test]
fn a_path_that_is_only_drawn_is_a_section_for_each_run() {
    let read = read_shape_of(
        "<path><move x=\"0\" y=\"0\"/><line x=\"100\" y=\"0\"/><move x=\"0\" y=\"50\"/><line x=\"100\" y=\"50\"/><move x=\"0\" y=\"100\"/><line x=\"100\" y=\"100\"/></path><stroke/>",
    );
    assert_eq!(flags(&read), [(true, false); 3]);
    assert_eq!(warning(&read, "drawio_stencil_overlap").0, 0);
}

#[test]
fn rings_that_cross_the_other_way_round_or_cross_themselves_are_counted() {
    let read = read_rings(&[(0.0, 0.0, 60.0, 60.0, true), (40.0, 40.0, 100.0, 100.0, false)]);
    assert_eq!(flags(&read), [(false, false); 2]);
    assert_eq!(warning(&read, "drawio_stencil_overlap").0, 1);
    // A ring whose two sides cross, and a box apart from it.
    let knot = "<path><move x=\"0\" y=\"0\"/><line x=\"40\" y=\"40\"/><line x=\"40\" y=\"0\"/><line x=\"0\" y=\"40\"/><close/><move x=\"60\" y=\"60\"/><line x=\"90\" y=\"60\"/><line x=\"90\" y=\"90\"/><close/></path><fillstroke/>";
    let read = read_shape_of(knot);
    assert_eq!(flags(&read), [(false, false); 2]);
    assert_eq!(warning(&read, "drawio_stencil_overlap").0, 1);
}

#[test]
fn a_figure_painted_inside_a_solid_path_of_two_rings_makes_no_hole() {
    let rings = [WHOLE, (10.0, 60.0, 30.0, 80.0, true)];
    let foreground = format!("{}<fillstroke/><rect x=\"15\" y=\"65\" w=\"10\" h=\"10\"/><fillstroke/>", path(&rings, true));
    let read = read_shape_of(&foreground);
    assert!([(5.0, 5.0), (20.0, 70.0), (12.0, 62.0)].into_iter().all(|p| filled(&read, p)));
    assert_eq!(warning(&read, "drawio_stencil_overlap").0, 0);
}
