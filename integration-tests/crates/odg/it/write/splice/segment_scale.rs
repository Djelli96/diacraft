//! At the writer's level: a one-dimensional shape of a geometry of its own, on a page with a scale, is read back as the segment it is, whether the drawing is smaller on paper or larger than it is.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Connect, Document, Row, Section, Shape, Value};
use diacraft_odg::{Limits, WriteOptions, read, write_with};

use crate::package::flat_write::second_save_is_no_edit;
use crate::support::drawing::{Drawing, settings};
use crate::write::plan::write_core::{Open, open_bytes, part, real};

/// The scales of the pages: so much of paper to so much of the drawing.
const SCALES: [(u32, u32); 8] = [(1, 100), (1, 20), (1, 1), (2, 1), (3, 1), (20, 1), (125, 3), (1_000, 1)];

/// A page of the scale with two rectangles, 2 cm wide on paper.
fn scaled((paper, drawing): (u32, u32)) -> Open {
    let rect = |id: &str, x: &str| {
        format!(
            r#"<draw:custom-shape xml:id="{id}" draw:name="{id}" svg:x="{x}" svg:y="1cm" svg:width="2cm" svg:height="2cm"><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="rectangle"/></draw:custom-shape>"#
        )
    };
    let mut d = Drawing::a4().page(&(rect("a", "1cm") + &rect("b", "9cm")));
    let item = |name: &str, value: u32| format!(r#"<config:config-item config:name="{name}" config:type="int">{value}</config:config-item>"#);
    d.settings = Some(settings(&(item("ScaleNumerator", paper) + &item("ScaleDenominator", drawing))));
    open_bytes(d.bytes())
}

/// A zigzag from (1, 2) to (3, 2.5) inches of paper, 0.2 inch high there, in lengths of the drawing `by` times as long.
fn zigzag(id: u32, by: f64) -> Shape {
    let inches = |v: f64| Cell::constant(Value::from_number(v * by).unwrap()).with_unit("IN");
    let length = 2.0f64.hypot(0.5);
    let mut geometry = Section::new("Geometry", Some(0));
    geometry.cells.insert(CellName::new("NoFill"), Cell::constant(Value::from_number(1.0).unwrap()));
    for (at, (x, y)) in (1u32..).zip([(0.0, 0.0), (length * 0.45, 0.2), (length * 0.55, -0.2), (length, 0.0)]) {
        let mut row = Row { row_type: Some(Arc::from(if at == 1 { "MoveTo" } else { "LineTo" })), ix: Some(at), ..Row::default() };
        row.cells.insert(CellName::new("X"), inches(x));
        row.cells.insert(CellName::new("Y"), inches(y));
        geometry.rows.push(Arc::new(row));
    }
    let mut shape = Shape::new(id);
    let sheet = Arc::make_mut(&mut shape.sheet);
    let lengths = [
        ("BeginX", 1.0),
        ("BeginY", 2.0),
        ("EndX", 3.0),
        ("EndY", 2.5),
        ("PinX", 2.0),
        ("PinY", 2.25),
        ("Width", length),
        ("Height", 0.0),
        ("LocPinX", length / 2.0),
        ("LocPinY", 0.0),
    ];
    for (name, v) in lengths {
        sheet.cells.insert(CellName::new(name), inches(v));
    }
    sheet.cells.insert(CellName::new("Angle"), Cell::constant(Value::from_number(0.5f64.atan2(2.0)).unwrap()));
    sheet.sections.push(Arc::new(geometry));
    shape
}

/// The ends and the rows of the geometry of the shape 7, on paper.
fn drawn(doc: &Document, by: f64) -> Vec<f64> {
    let shape = doc.pages.get(0).unwrap().shapes.iter().find(|shape| shape.id == 7).expect("the segment");
    let number = |cell: Option<&Cell>| cell.and_then(|cell| cell.value.as_ref()?.number()).unwrap_or(f64::NAN) / by;
    let mut out: Vec<f64> = ["BeginX", "BeginY", "EndX", "EndY", "Width", "Height"].into_iter().map(|name| number(shape.sheet.cell(name))).collect();
    let geometry = shape.sheet.sections.iter().find(|section| section.name.as_str() == "Geometry").expect("a geometry");
    out.extend(geometry.rows.iter().flat_map(|row| ["X", "Y"].map(|name| number(row.cells.get(name)))));
    out
}

fn same(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-6)
}

/// **A segment written as the outline it draws**, or glued at both ends as a connector, is the segment again in the file read back, in a new file and in one saved into, at every scale. A second save
/// of it is no edit.
#[test]
fn a_segment_on_a_page_of_any_scale_is_read_back_as_it_is() {
    let mut failed: Vec<String> = Vec::new();
    for scale in SCALES {
        let by = f64::from(scale.1) / f64::from(scale.0);
        for glued in [false, true] {
            let mut o = scaled(scale);
            let page = Arc::make_mut(o.doc.pages.get_mut(0).unwrap());
            page.shapes.push(Arc::new(zigzag(7, by)));
            for (to, cell, part) in [(1, "BeginX", 9), (2, "EndX", 12)].into_iter().filter(|_| glued) {
                page.connects.push(Connect {
                    from_sheet: 7,
                    from_cell: Some(Arc::from(cell)),
                    from_part: Some(part),
                    to_sheet: to,
                    to_cell: Some(Arc::from("PinX")),
                    to_part: Some(3),
                    ..Connect::default()
                });
            }
            let want = drawn(&o.doc, by);
            for (into, saved) in [("a new file", write_with(&o.doc, None, &WriteOptions::default())), ("the file", real(&o.doc, &o.bytes, &o.index))]
            {
                let case = format!("{} to {}, glued {glued}, {into}", scale.0, scale.1);
                let saved = match saved {
                    Ok(saved) => saved,
                    Err(refused) => {
                        failed.push(format!("{case}: {refused}"));
                        continue;
                    }
                };
                let content = part(&saved.bytes, "content.xml");
                assert_eq!(content.contains("<draw:polyline "), !glued, "{case}: {content}");
                let back = read(&saved.bytes, &Limits::default()).expect("the file reads").0;
                if !same(&drawn(&back, by), &want) {
                    failed.push(format!("{case}: {:?} is read back as {:?}", want, drawn(&back, by)));
                }
                second_save_is_no_edit(&o.doc, &saved);
            }
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

/// **The points of an outline are as exact on paper as those of a drawing with no scale**: a hundredth of a millimetre of the page, however much larger than the drawing the page shows it.
#[test]
fn the_outline_of_a_segment_is_as_exact_on_paper_in_an_enlarged_drawing() {
    for scale in SCALES {
        let by = f64::from(scale.1) / f64::from(scale.0);
        let mut o = scaled(scale);
        Arc::make_mut(o.doc.pages.get_mut(0).unwrap()).shapes.push(Arc::new(zigzag(7, by)));
        let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|refused| panic!("{scale:?}: {refused}"));
        let content = part(&saved.bytes, "content.xml");
        let tag = content.split("<draw:polyline ").nth(1).and_then(|rest| rest.split('>').next()).expect("a polyline");
        let attr = |name: &str| {
            tag.split(&format!("{name}=\"")).nth(1).and_then(|rest| rest.split('"').next()).unwrap_or_else(|| panic!("no {name}: {tag}"))
        };
        let millimetres = |name: &str| attr(name).trim_end_matches("cm").parse::<f64>().unwrap() * 10.0;
        let sides: Vec<f64> = attr("svg:viewBox").split(' ').skip(2).map(|n| n.parse().unwrap()).collect();
        let last: Vec<f64> = attr("draw:points").split(' ').next_back().unwrap().split(',').map(|n| n.parse().unwrap()).collect();
        if scale.1 == 1 {
            assert_eq!((attr("svg:viewBox"), attr("draw:points")), ("0 0 5080 1270", "0,1270 2163,206 2917,1064 5080,0"), "{scale:?}: {tag}");
        }
        // The end of the segment is 3 inches from the left of the page and 2.5 from its bottom.
        let end = (
            millimetres("svg:x") + last[0] / sides[0] * millimetres("svg:width"),
            297.0 - millimetres("svg:y") - last[1] / sides[1] * millimetres("svg:height"),
        );
        assert!((end.0 - 76.2).abs() < 0.011 && (end.1 - 63.5).abs() < 0.011, "{scale:?}: the end is at {end:?} mm: {tag}");
    }
}
