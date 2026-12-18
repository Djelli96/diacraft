//! How far each shape made from rows is from the one before it: 3 % of the longer side of the page on paper, whatever the page's units and scale are,
//! through `Session::execute` as the control channel, the CLI and MCP call it.

use diacraft_doc::{CellAddr, CellEdit, SheetRef, Value, WriteOrigin};
use diacraft_engine::Session;
use serde_json::json;

use super::{costs, ids_of, number};
use crate::{blank_session, run};

/// Inches of a length in millimetres.
fn mm(n: f64) -> f64 {
    n / 25.4
}

/// Gives the page the size and the scale named, which are the ones.
fn page_of(s: &mut Session, kind: &str) {
    match kind {
        "a4 landscape" | "a4 portrait" | "letter landscape" | "letter portrait" => {
            let (paper, way) = kind.split_once(' ').unwrap();
            run(s, "page.size", json!({"preset": paper}));
            run(s, "page.orientation", json!({"orientation": way}));
        }
        "400 by 200 mm" => {
            run(s, "page.size", json!({"width": mm(400.0), "height": mm(200.0)}));
        }
        "400 by 200 mm at 1:10" => {
            run(s, "page.scale", json!({"preset": "metric_1_10"}));
            run(s, "page.size", json!({"width": mm(400.0), "height": mm(200.0)}));
        }
        other => panic!("no page called {other}"),
    }
}

/// How far right of the first shape, and how far below it, the second of two shapes made from rows stands, in inches of the drawing.
fn step_between(s: &mut Session) -> (f64, f64) {
    let set = costs(s);
    let answer = run(s, "data.create_shapes", json!({"set": set, "rows": [1, 2], "at": {"x": 2.0, "y": 6.0}}));
    let ids = ids_of(&answer);
    (number(s, ids[1], "PinX") - number(s, ids[0], "PinX"), number(s, ids[0], "PinY") - number(s, ids[1], "PinY"))
}

fn is_about(got: (f64, f64), want: f64, why: &str) {
    assert!((got.0 - want).abs() < 1e-6 && (got.1 - want).abs() < 1e-6, "{why}: right {} and down {}, wanted {want} each", got.0, got.1);
}

/// 8.91 mm on A4 in landscape and in portrait (3 % of the width of 210 mm would be 6.3 mm), 12 mm on a page of 400 by 200 mm, and 0.33 in on Letter, on paper. At the drawing scale
/// 1:10 a page of 400 by 200 mm steps 12 mm on paper, which is 120 mm in the drawing.
#[test]
fn the_step_is_three_percent_of_the_longer_side_of_the_page_on_paper() {
    for (kind, want) in [
        ("a4 landscape", mm(8.91)),
        ("a4 portrait", mm(8.91)),
        ("400 by 200 mm", mm(12.0)),
        ("400 by 200 mm at 1:10", mm(120.0)),
        ("letter landscape", 0.33),
        ("letter portrait", 0.33),
    ] {
        let mut s = blank_session();
        page_of(&mut s, kind);
        is_about(step_between(&mut s), want, kind);
    }
}

/// Project rule: a page whose width and height are not numbers above 0 steps a quarter of an inch.
#[test]
fn a_page_whose_size_says_nothing_steps_a_quarter_of_an_inch() {
    let mut s = blank_session();
    s.edit("test: no size", |d| {
        for name in ["PageWidth", "PageHeight"] {
            d.write_cell(&SheetRef::Page(1), &CellAddr::direct(name), CellEdit::Value(Value::from_text("0")), WriteOrigin::Drawing).unwrap();
        }
        Ok(())
    })
    .unwrap();
    is_about(step_between(&mut s), 0.25, "no size");
}
