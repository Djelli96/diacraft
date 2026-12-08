//! **A shape dropped or moved onto a connector splits it** (and its V4).
//!
//! The drawings are new blank drawings (their page writes `PageShapeSplit` 1, the owner's ruling of 2026-11-29) with two rectangles, A on the left and B on the right, joined by a
//! connector from A to B that runs level between them; C is the shape dropped or moved onto it.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Owner, Resolver, Row, Section, SheetRef, Value as Held};
use diacraft_engine::Session;
use diacraft_engine::draw::{EndGlue, connector_info};
use serde_json::{Value, json};

use crate::edit::{doc, id_of};
use crate::edit_foreign::Dir;
use crate::hyperlinks::edit_shape;
use crate::{check_session, run};

/// Where A and B go (inches): level with each other, six inches apart, so that the connector between them is one level leg at `Y`.
const Y: f64 = 4.0;
const A_X: f64 = 2.0;
const B_X: f64 = 8.0;
/// The middle of the connector, where C is dropped.
const MIDDLE: f64 = 5.0;

/// A new blank US drawing with A, B and the connector from A to B → (session, A, B, the connector).
fn drawing() -> (Session, u32, u32, u32) {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": "us" }));
    let a = id_of(&run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": A_X, "y": Y })));
    let b = id_of(&run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": B_X, "y": Y })));
    let x = id_of(&run(&mut s, "connector.add", json!({ "from": { "id": a }, "to": { "id": b } })));
    (s, a, b, x)
}

/// The shapes the two ends of connector `id` are glued to.
fn ends(s: &Session, id: u32) -> (Option<u32>, Option<u32>) {
    let info = connector_info(doc(s), 1, id);
    (info.begin.map(EndGlue::shape), info.end.map(EndGlue::shape))
}

/// Every pair of shapes some connector of page 1 joins, as (begin, end), with the connector.
fn joined(s: &Session) -> Vec<(u32, u32, u32)> {
    let d = doc(s);
    let ids: Vec<u32> = d.page(1).unwrap().shapes.iter().map(|shape| shape.id).collect();
    ids.into_iter()
        .filter_map(|id| {
            let info = connector_info(d, 1, id);
            Some((info.begin?.shape(), info.end?.shape(), id))
        })
        .collect()
}

fn number(s: &Session, id: u32, cell: &str) -> f64 {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    Resolver::new(d).resolve(&SheetRef::Shape(at), &CellAddr::direct(cell)).unwrap().value.cell.unwrap().value.as_ref().unwrap().number().unwrap()
}

fn undo_steps(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

/// The connector a split added, from the answer's `split`.
fn added(answer: &Value) -> u32 {
    u32::try_from(answer["split"]["added"].as_u64().unwrap_or_else(|| panic!("no split in {answer}"))).unwrap()
}

/// Given a connector from A to B with splitting on at all three levels, when a 2-D shape C is dropped on it, expect connectors A to C and C to B and none from A to B, in the
/// drop's one undo step; C stays where it fell; undo leaves the one connector from A to B.
#[test]
fn v4_a_shape_dropped_on_a_connector_splits_it_into_a_to_c_and_c_to_b_in_one_undo_step() {
    let (mut s, a, b, x) = drawing();
    let before = doc(&s).clone();
    let steps = undo_steps(&s);
    let answer = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": MIDDLE, "y": Y }));
    let c = id_of(&answer);
    assert_eq!(answer["split"]["cut"], x, "{answer}");
    let y = added(&answer);
    assert_eq!(ends(&s, x), (Some(a), Some(c)), "the first part keeps its begin glue and ends at C");
    assert_eq!(ends(&s, y), (Some(c), Some(b)), "the second part begins at C and keeps the end glue");
    let pairs: Vec<(u32, u32)> = joined(&s).into_iter().map(|(from, to, _)| (from, to)).collect();
    assert!(!pairs.contains(&(a, b)), "no connector from A to B is left: {pairs:?}");
    assert_eq!(pairs.iter().filter(|p| **p == (a, c)).count(), 1, "{pairs:?}");
    assert_eq!(pairs.iter().filter(|p| **p == (c, b)).count(), 1, "{pairs:?}");
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");
    // The split does not move the dropped shape.
    assert!((number(&s, c, "PinX") - MIDDLE).abs() < 1e-9 && (number(&s, c, "PinY") - Y).abs() < 1e-9);
    // The second part is the first's kind: the same master (none here) and its arrowhead at B.
    let d = doc(&s);
    let (first, second) = (d.find_shape(Owner::Page(1), x).unwrap(), d.find_shape(Owner::Page(1), y).unwrap());
    assert_eq!(d.shape(&first).unwrap().master, d.shape(&second).unwrap().master);
    assert_eq!(number(&s, y, "EndArrow"), number(&s, x, "EndArrow"));
    assert_eq!(check_session(&s), Ok(()));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s).pages, before.pages, "undo leaves the one connector from A to B");
    assert_eq!(ends(&s, x), (Some(a), Some(b)));
}

/// The page's switch off (`PageShapeSplit` 0) splits nothing, whatever the two shapes say.
#[test]
fn the_page_switch_off_splits_nothing() {
    let (mut s, a, b, x) = drawing();
    run(&mut s, "page.set_routing", json!({ "split": false }));
    let answer = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": MIDDLE, "y": Y }));
    assert!(answer.get("split").is_none(), "{answer}");
    assert_eq!(ends(&s, x), (Some(a), Some(b)));
    assert_eq!(joined(&s).len(), 1);
}

/// The connector's switch off (`ShapeSplittable` 0 on the connector) splits nothing.
#[test]
fn a_connector_that_is_not_splittable_is_not_split() {
    let (mut s, a, b, x) = drawing();
    run(&mut s, "sheet.set_cell", json!({ "id": x, "page": 1, "cell": "ShapeSplittable", "formula": "0" }));
    let answer = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": MIDDLE, "y": Y }));
    assert!(answer.get("split").is_none(), "{answer}");
    assert_eq!(ends(&s, x), (Some(a), Some(b)));
}

/// The dropped shape's switch off (`ShapeSplit` 0) splits nothing: C, dropped away from the connector and given `ShapeSplit` 0, is moved onto it.
#[test]
fn a_shape_that_does_not_split_leaves_the_connector_whole() {
    let (mut s, a, b, x) = drawing();
    let c = id_of(&run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": MIDDLE, "y": 1.0 })));
    run(&mut s, "sheet.set_cell", json!({ "id": c, "page": 1, "cell": "ShapeSplit", "formula": "0" }));
    let answer = run(&mut s, "shape.move", json!({ "ids": [c], "dx": 0.0, "dy": Y - 1.0 }));
    assert!(answer.get("split").is_none(), "{answer}");
    assert_eq!(ends(&s, x), (Some(a), Some(b)));
    // The same shape with `ShapeSplit` 1 splits it when it is moved off and back on.
    run(&mut s, "sheet.set_cell", json!({ "id": c, "page": 1, "cell": "ShapeSplit", "formula": "1" }));
    run(&mut s, "shape.move", json!({ "ids": [c], "dx": 0.0, "dy": -3.0 }));
    let answer = run(&mut s, "shape.move", json!({ "ids": [c], "dx": 0.0, "dy": 3.0 }));
    assert_eq!(answer["split"]["cut"], x, "{answer}");
    assert_eq!(ends(&s, x), (Some(a), Some(c)));
}

/// A shape moved onto a connector splits it as a drop does, in the move's one undo step, and stays where the move put it.
#[test]
fn a_shape_moved_onto_a_connector_splits_it_in_the_moves_one_undo_step() {
    let (mut s, a, b, x) = drawing();
    let c = id_of(&run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": MIDDLE, "y": 1.0 })));
    let before = doc(&s).clone();
    let steps = undo_steps(&s);
    let answer = run(&mut s, "shape.move", json!({ "ids": [c], "dx": 0.0, "dy": Y - 1.0 }));
    assert_eq!(answer["split"]["cut"], x, "{answer}");
    let y = added(&answer);
    assert_eq!(ends(&s, x), (Some(a), Some(c)));
    assert_eq!(ends(&s, y), (Some(c), Some(b)));
    assert_eq!(undo_steps(&s), steps + 1, "one undo step");
    assert!((number(&s, c, "PinX") - MIDDLE).abs() < 1e-9 && (number(&s, c, "PinY") - Y).abs() < 1e-9);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s).pages, before.pages);
}

/// Drops and moves that split nothing: a one-dimensional shape dropped on the connector, a shape dropped away from it, and several shapes moved onto it together.
#[test]
fn a_one_dimensional_shape_a_drop_elsewhere_and_a_move_of_several_split_nothing() {
    let (mut s, a, b, x) = drawing();
    let line = run(&mut s, "shape.drop", json!({ "master": "connectors.dynamic-connector", "page": 1, "x": MIDDLE, "y": Y }));
    assert!(line.get("split").is_none(), "a 1-D shape splits nothing: {line}");
    let away = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": MIDDLE, "y": 1.0 }));
    assert!(away.get("split").is_none(), "{away}");
    let c = id_of(&away);
    let d = id_of(&run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": MIDDLE + 2.0, "y": 7.0 })));
    let both = run(&mut s, "shape.move", json!({ "ids": [c, d], "dx": 0.0, "dy": Y - 1.0 }));
    assert!(both.get("split").is_none(), "a move of several shapes splits nothing: {both}");
    assert_eq!(ends(&s, x), (Some(a), Some(b)));
}

/// The two parts of a split come back from a VSDX save glued as they were: A to C and C to B, and none from A to B.
#[test]
fn a_split_comes_back_from_a_vsdx_save_glued_as_it_was() {
    let dir = Dir::new();
    let (mut s, a, b, x) = drawing();
    let answer = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": MIDDLE, "y": Y }));
    let (c, y) = (id_of(&answer), added(&answer));
    let path = dir.path("split.vsdx");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": path }));
    assert_eq!(ends(&back, x), (Some(a), Some(c)));
    assert_eq!(ends(&back, y), (Some(c), Some(b)));
    let pairs: Vec<(u32, u32)> = joined(&back).into_iter().map(|(from, to, _)| (from, to)).collect();
    assert!(!pairs.contains(&(a, b)), "{pairs:?}");
    assert_eq!(check_session(&back), Ok(()));
}

/// A cell held anywhere decides. A `ShapeSplit` of 0 on the master's shape (as a file's master may hold it, where the root holds 0) keeps its instances from splitting.
#[test]
fn a_switch_held_by_the_master_decides_for_its_instances() {
    let (mut s, a, b, x) = drawing();
    // The drop's answer names the master in the drawing.
    let master = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": MIDDLE, "y": 1.0 }))["master"].as_u64().unwrap();
    run(&mut s, "sheet.set_cell", json!({ "master": master, "id": 5, "cell": "ShapeSplit", "formula": "0" }));
    let answer = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": MIDDLE, "y": Y }));
    assert!(answer.get("split").is_none(), "the master's 0 decides: {answer}");
    assert_eq!(ends(&s, x), (Some(a), Some(b)));
}

/// The cell a sheet holds itself, as a number: `None` when it holds none.
fn own(sheet: &diacraft_doc::Sheet, name: &str) -> Option<f64> {
    sheet.cell(name).and_then(|c| c.value.as_ref()?.number())
}

/// The owner's ruling of 2026-11-30 (c): a built-in 2-D master holds `ShapeSplit` 1, a connector master and a connector DiaCraft makes hold `ShapeSplittable` 1, as the
/// reference's masters do, so that a file DiaCraft saves splits elsewhere too; a VSDX save and reopen keeps them.
#[test]
fn built_in_masters_and_the_connectors_diacraft_makes_hold_the_split_cells_and_a_vsdx_save_keeps_them() {
    let dir = Dir::new();
    let (mut s, _, _, x) = drawing();
    let line = run(&mut s, "shape.drop", json!({ "master": "connectors.dynamic-connector", "page": 1, "x": MIDDLE, "y": 7.0 }));
    let rectangle_master = {
        let d = doc(&s);
        d.shape(&d.find_shape(Owner::Page(1), 1).unwrap()).unwrap().master.unwrap()
    };
    let line_master = u32::try_from(line["master"].as_u64().unwrap()).unwrap();
    let check = |s: &Session, words: &str| {
        let d = doc(s);
        let master_shape = |m: u32| d.master(m).unwrap().shapes.iter().next().unwrap().sheet.clone();
        assert_eq!(own(&master_shape(rectangle_master), "ShapeSplit"), Some(1.0), "{words}: a 2-D master splits");
        assert_eq!(own(&master_shape(rectangle_master), "ShapeSplittable"), None, "{words}: and is no splittable line");
        assert_eq!(own(&master_shape(line_master), "ShapeSplittable"), Some(1.0), "{words}: a connector master may be split");
        assert_eq!(own(&master_shape(line_master), "ShapeSplit"), None, "{words}");
        let made = d.shape(&d.find_shape(Owner::Page(1), x).unwrap()).unwrap().sheet.clone();
        assert_eq!(own(&made, "ShapeSplittable"), Some(1.0), "{words}: a connector connector.add makes may be split");
    };
    check(&s, "made");
    let path = dir.path("cells.vsdx");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": path }));
    check(&back, "after a VSDX save and reopen");
}

/// A shape whose box reaches both ends of a connector (it fills the gap between the two shapes the connector joins) splits nothing: each part would have no length.
#[test]
fn a_shape_that_fills_the_gap_between_the_ends_splits_nothing() {
    let (mut s, a, _, x) = drawing();
    let c = id_of(&run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": MIDDLE, "y": Y })));
    assert_eq!(ends(&s, x), (Some(a), Some(c)), "V4 first");
    // A is 1.5 wide at 2 (its right side at 2.75) and C at 5 (its left side at 4.25): a rectangle 1.5 wide at 3.5 reaches both ends of the connector from A to C.
    let filler = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": 3.5, "y": Y }));
    assert!(filler.get("split").is_none(), "{filler}");
    assert_eq!(ends(&s, x), (Some(a), Some(c)));
}

/// Where the page point `p` is in the frame of shape `id`, a top-level shape that is not flipped: turned back about its pin by its angle, from its local pin. A cell the shape does not
/// hold reads 0.
fn local_of(s: &Session, id: u32, p: (f64, f64)) -> (f64, f64) {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    let res = Resolver::new(d);
    let held = |name: &str| {
        res.resolve(&SheetRef::Shape(at.clone()), &CellAddr::direct(name)).and_then(|f| f.value.cell?.value.as_ref()?.number()).unwrap_or(0.0)
    };
    assert_eq!((held("FlipX"), held("FlipY")), (0.0, 0.0), "not flipped");
    let (dx, dy) = (p.0 - held("PinX"), p.1 - held("PinY"));
    let (sin, cos) = held("Angle").sin_cos();
    (held("LocPinX") + dx * cos + dy * sin, held("LocPinY") - dx * sin + dy * cos)
}

/// Gives shape `id` a `Geometry` section of a `MoveTo` and one `PolylineTo` row, in the shape's own frame: the pen starts at `from`, goes to `via` in turn and ends at `to` (all page
/// inches).
fn polyline_route(s: &mut Session, id: u32, from: (f64, f64), via: &[(f64, f64)], to: (f64, f64)) {
    let held = |v: f64| Cell::constant(Held::from_text(&v.to_string())).with_unit("IN");
    let mut vertices = String::from("POLYLINE(1,1");
    for p in via {
        let p = local_of(s, id, *p);
        vertices.push_str(&format!(",{},{}", p.0, p.1));
    }
    vertices.push(')');
    let row = |ix: u32, kind: &str, at: (f64, f64), a: Option<Cell>| {
        let mut row = Row { ix: Some(ix), row_type: Some(Arc::from(kind)), ..Row::default() };
        row.cells.insert("X".into(), held(at.0));
        row.cells.insert("Y".into(), held(at.1));
        if let Some(a) = a {
            row.cells.insert("A".into(), a);
        }
        Arc::new(row)
    };
    let constructor = Cell::constant(Held::from_text(&vertices)).with_unit("POLYLINE");
    let (first, last) = (local_of(s, id, from), local_of(s, id, to));
    edit_shape(s, id, |shape| {
        let sheet = Arc::make_mut(&mut shape.sheet);
        sheet.sections.retain(|section| section.name.as_str() != "Geometry");
        let mut geometry = Section::new("Geometry", Some(0));
        geometry.rows.push(row(1, "MoveTo", first, None));
        geometry.rows.push(row(2, "PolylineTo", last, Some(constructor)));
        sheet.sections.push(Arc::new(geometry));
    });
}

/// CodeRabbit s6-18 #19: a connector's path is every vertex of its rows, not the line from the begin to the end of a `PolylineTo` row. A shape dropped on that chord,
/// away from the path, splits nothing; a shape dropped on the path splits it.
#[test]
fn a_polyline_route_is_split_on_its_path_and_not_on_the_chord_between_its_ends() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": "us" }));
    let x = id_of(&run(&mut s, "connector.add", json!({ "from": { "x": 1.0, "y": 2.0 }, "to": { "x": 7.0, "y": 2.0 } })));
    polyline_route(&mut s, x, (1.0, 2.0), &[(1.0, 6.0), (7.0, 6.0)], (7.0, 2.0));
    let on_the_chord = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": 4.0, "y": 2.0 }));
    assert!(on_the_chord.get("split").is_none(), "the path passes four inches above: {on_the_chord}");
    let on_the_path = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": 4.0, "y": 6.0 }));
    assert_eq!(on_the_path["split"]["cut"], x, "the top of the path: {on_the_path}");
}

/// CodeRabbit s6-18 #14: a shape that names the connector in a formula of a `Geometry` row (not only in a cell of its own) is held by it and never splits it.
#[test]
fn a_shape_whose_geometry_row_names_the_connector_does_not_split_it() {
    let (mut s, a, b, x) = drawing();
    let c = id_of(&run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": MIDDLE, "y": 1.0 })));
    let formula = format!("Width*1+Sheet.{x}!Width*0");
    run(&mut s, "sheet.set_cell", json!({ "id": c, "page": 1, "cell": "Geometry1.X2", "formula": formula }));
    let answer = run(&mut s, "shape.move", json!({ "ids": [c], "dx": 0.0, "dy": Y - 1.0 }));
    assert!(answer.get("split").is_none(), "the shape depends on the connector: {answer}");
    assert_eq!(ends(&s, x), (Some(a), Some(b)));
    assert_eq!(joined(&s).len(), 1);
}
