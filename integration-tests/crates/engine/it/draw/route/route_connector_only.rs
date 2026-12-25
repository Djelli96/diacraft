//! **The connector commands are for connectors only.** A connector style, Reset Connector and a moved leg are refused in words for every other line, which keeps its
//! drawing, and a call that names connectors and other lines together is refused whole.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::support::native_common::Dir;
use crate::support::odg_build::Drawing;
use crate::{blank_session, run, snapshot};

/// A line of the Line tool, the first callout of Insert Callout, the Callout of the walls stencil and a Wall turned aslant: no connector among them.
fn other_lines(s: &mut Session) -> Vec<(&'static str, u32)> {
    let line = id_of(&run(s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1, 8], [5, 7]]})));
    let callout = id_of(&run(s, "callout.insert", json!({"page": 1, "x": 2, "y": 5})));
    let walls_callout = drop_shape(s, "walls-doors-windows.callout", 6.0, 5.0);
    let wall = drop_shape(s, "walls-shell-structure.wall", 4.0, 3.0);
    run(s, "shape.rotate", json!({"ids": [wall], "by": 30}));
    vec![("a drawn line", line), ("an inserted callout", callout), ("a walls callout", walls_callout), ("a slanted wall", wall)]
}

/// The calls that give a shape a route by its `ID`.
fn route_calls(ids: &[u32]) -> Vec<(&'static str, Value)> {
    let mut calls = vec![
        ("connector.style", json!({"ids": ids, "style": "curved"})),
        ("connector.style", json!({"ids": ids, "style": "tree"})),
        ("connector.reset", json!({"ids": ids})),
    ];
    if let [id] = ids {
        calls.push(("connector.edit_path", json!({"id": id, "leg": 0, "to": 9.0})));
    }
    calls
}

fn refused(s: &mut Session, what: &str, ids: &[u32], named: u32) {
    let before = snapshot(s);
    for (command, params) in route_calls(ids) {
        let answer = s.execute(command, &params);
        let words = answer.map(|v| v.to_string()).map_err(|e| e.to_string());
        assert!(matches!(&words, Err(e) if e.contains(&format!("shape {named} is not a connector"))), "{command} on {what}: {words:?}");
        assert_eq!(snapshot(s), before, "{command} on {what} changed the drawing");
    }
}

#[test]
fn a_line_that_is_no_connector_is_refused_a_route() {
    let mut s = blank_session();
    for (what, id) in other_lines(&mut s) {
        refused(&mut s, what, &[id], id);
    }
}

#[test]
fn a_call_that_names_a_connector_and_another_line_is_refused_whole() {
    let mut s = blank_session();
    let (a, b) = (drop_shape(&mut s, "rectangle", 2.0, 4.0), drop_shape(&mut s, "rectangle", 8.0, 4.0));
    let wire = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}})));
    for (what, id) in other_lines(&mut s) {
        refused(&mut s, what, &[wire, id], id);
    }
    assert_eq!(doc(&s).page(1).unwrap().shapes.len(), 7, "the drawing holds all seven shapes");
}

#[test]
fn a_plain_line_of_an_odg_file_is_refused_a_route_and_the_file_saves() {
    let dir = Dir::new();
    let ends = r#"svg:x1="1cm" svg:y1="1cm" svg:x2="4cm" svg:y2="3cm""#;
    let path = dir.write("line.odg", &Drawing::new().page(&format!(r#"<draw:line {ends}><text:p/></draw:line>"#)).bytes());
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    let line = doc(&s).pages.get(0).unwrap().shapes.iter().next().unwrap().id;
    refused(&mut s, "a line of an .odg file", &[line], line);
    run(&mut s, "shape.move", json!({"ids": [line], "dx": 0.5, "dy": 0.0}));
    run(&mut s, "file.save", json!({}));
}
