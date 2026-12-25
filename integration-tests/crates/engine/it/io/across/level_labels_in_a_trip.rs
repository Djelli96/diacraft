//! A label on a bend whose chord is level, or level but for the rounding of its ends, is written to a VSDX file as on a level chord: its `TxtAngle` takes no turn of the chord back
//! (N5 of is about a chord that tilts). A half turn of the shape a connector leaves gives such a chord, 6.1e-16 rad, and an
//! `.odg` file reads it back at 0, so the drawing written to a VSDX file before and after an `.odg` round trip held a formula on the one side alone.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use serde_json::json;

use crate::draw::shapes::edit::{doc, id_of, num};
use crate::run;
use crate::support::native_common::{Dir, opened};

/// The formula and the value of the cell `name` of shape `id` on the first page of a file read back.
fn cell_of(file: &Document, id: u32, name: &str) -> (Option<String>, Option<f64>) {
    let page = file.pages.iter().next().expect("the file has a page");
    let at = file.find_shape(Owner::Page(page.id), id).unwrap_or_else(|| panic!("the file has no shape {id}"));
    let resolver = Resolver::new(file);
    let found = resolver.resolve(&SheetRef::Shape(at), &CellAddr::direct(name)).unwrap_or_else(|| panic!("shape {id} has no {name}"));
    let cell = found.formula.cell;
    (cell.and_then(|c| c.formula.text()).map(str::to_owned), found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()))
}

fn vsdx_of(dir: &Dir, name: &str) -> Document {
    diacraft_vsdx::read(&dir.read(name), &diacraft_vsdx::Limits::default()).unwrap().0
}

fn drop_on(s: &mut Session, master: &str, x: f64, y: f64) -> u32 {
    let stencil = master.split('.').next().unwrap();
    id_of(&run(s, "shape.drop", json!({"master": master, "stencil": stencil, "page": 1, "x": x, "y": y})))
}

/// A space plan's curved panel and corner surface joined by a connector with a label, two more shapes beside them, and the panel turned by a half turn: the connector goes round from
/// the panel's far side, its label is placed anew, and its chord is level but for the rounding of the turn. → the session and the connector's `ID`.
fn turned_plan() -> (Session, u32) {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"template": "space_plan", "units": "metric"}));
    let panel = drop_on(&mut s, "cubicles.curved-panel", 0.825, 6.843);
    run(&mut s, "shape.set_text", json!({"id": panel, "text": "Check order"}));
    let surface = drop_on(&mut s, "cubicles.corner-surface", 3.05, 5.968);
    drop_on(&mut s, "office-equipment.lsx", 5.48, 6.869);
    drop_on(&mut s, "office-furniture.corner-surface", 7.138, 6.741);
    let link = id_of(&run(&mut s, "connector.add", json!({"from": {"id": panel}, "to": {"id": surface}, "page": 1})));
    run(&mut s, "shape.set_text", json!({"id": link, "text": "yes"}));
    run(&mut s, "shape.rotate", json!({"ids": [panel], "page": 1, "by": 180}));
    (s, link)
}

#[test]
fn a_label_on_a_chord_level_but_for_rounding_is_written_as_on_a_level_chord_before_and_after_an_odg_trip() {
    let (mut s, link) = turned_plan();
    let angle = num(doc(&s), link, "Angle");
    assert!(angle != 0.0 && angle.abs() < 1.0e-12, "the case needs a chord level but for rounding, and the connector's angle is {angle} rad");
    let dir = Dir::new();
    run(&mut s, "file.save_as", json!({"path": dir.path("direct.vsdx")}));
    run(&mut s, "file.save_as", json!({"path": dir.path("trip.odg")}));
    let mut back = opened(&dir.path("trip.odg"));
    run(&mut back, "file.save_as", json!({"path": dir.path("trip.vsdx")}));
    let (direct, trip) = (cell_of(&vsdx_of(&dir, "direct.vsdx"), link, "TxtAngle"), cell_of(&vsdx_of(&dir, "trip.vsdx"), link, "TxtAngle"));
    assert_eq!(direct.0, None, "the label of a level chord keeps its own turn, with no turn of the chord taken back: {direct:?}");
    assert_eq!(direct, trip, "the label's TxtAngle written before the .odg round trip and after it");
}
