//! A plain message line between two lifelines, as a VSDX file of another program holds it, saved as `.odg` and edited at its ends: the edit draws its first path anew between them,
//! and its hidden second path follows by its formulas. The `.odg` holds it as a `draw:line`, whose element draws the first path from its two ends alone, so both paths
//! ride in DiaCraft's data and the save goes through, every row and formula coming back as the session has them.

use diacraft_doc::{Document, Owner, Resolver, SectionKey, SheetRef};
use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape, shape_with};
use serde_json::{Value, json};

use crate::draw::shapes::edit::doc;
use crate::run;
use crate::support::native_common::{Dir, opened};

/// The number of the message's master, which says it is centre to centre.
const MASTER: u32 = 9;

/// The message's `ID`, its ends, and its fixed height.
const LINE: u32 = 30;
const BEGIN: (f64, f64) = (2.0, 5.0);
const END: (f64, f64) = (5.0, 5.0);
const HEIGHT: f64 = 0.25;

/// The rows of the message's path `ix`: (row type, X, Y, the formulas of X and Y).
type Rows = Vec<(String, f64, f64, Option<String>, Option<String>)>;

/// A row of a path, its `X` and `Y` each a number or a number with its formula.
fn row(kind: &str, ix: u32, x: (f64, Option<&str>), y: (f64, Option<&str>)) -> String {
    let cell = |name: &str, (v, f): (f64, Option<&str>)| match f {
        Some(f) => format!(r#"<Cell N="{name}" V="{v}" F="{f}"/>"#),
        None => format!(r#"<Cell N="{name}" V="{v}"/>"#),
    };
    format!(r#"<Row T="{kind}" IX="{ix}">{}{}</Row>"#, cell("X", x), cell("Y", y))
}

/// The message as the other program writes it: one-dimensional, both ends free, no route style of its own (its master's is centre to centre), its width the run of its ends and its
/// height fixed, a visible straight path of numbers across the middle of its box and, with `hidden`, a hidden path whose rows take theirs from it.
fn message(hidden: bool) -> String {
    let (run_x, middle) = (END.0 - BEGIN.0, HEIGHT / 2.0);
    let cells = format!(
        r##"<Cell N="BeginX" V="{bx}"/><Cell N="BeginY" V="{by}"/><Cell N="EndX" V="{ex}"/><Cell N="EndY" V="{ey}"/>
<Cell N="PinX" V="{px}" F="GUARD((BeginX+EndX)/2)"/><Cell N="PinY" V="{py}" F="GUARD((BeginY+EndY)/2)"/>
<Cell N="Width" V="{run_x}" F="GUARD(EndX-BeginX)"/><Cell N="Height" V="{HEIGHT}" F="GUARD(0.25IN)"/>
<Cell N="LocPinX" V="{lx}" F="GUARD(Width*0.5)"/><Cell N="LocPinY" V="{middle}" F="GUARD(Height*0.5)"/><Cell N="Angle" V="0" F="GUARD(0DA)"/>
<Cell N="ObjType" V="2"/><Cell N="LinePattern" V="1"/><Cell N="LineColor" V="#000000"/><Cell N="LineWeight" V="0.01"/>"##,
        bx = BEGIN.0,
        by = BEGIN.1,
        ex = END.0,
        ey = END.1,
        px = (BEGIN.0 + END.0) / 2.0,
        py = (BEGIN.1 + END.1) / 2.0,
        lx = run_x / 2.0,
    );
    let path = [row("MoveTo", 1, (0.0, None), (middle, None)), row("LineTo", 2, (run_x, None), (middle, None))].concat();
    let follows = [
        row("MoveTo", 1, (0.0, Some("Geometry1.X1")), (middle, Some("Geometry1.Y1"))),
        row("LineTo", 2, (run_x, Some("Geometry1.X2")), (middle, Some("Geometry1.Y2"))),
    ]
    .concat();
    let mut sections = format!(r#"<Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/>{path}</Section>"#);
    if hidden {
        sections += &format!(r#"<Section N="Geometry" IX="1"><Cell N="NoFill" V="1"/><Cell N="NoShow" V="1"/>{follows}</Section>"#);
    }
    shape_with(LINE, &format!(r#" Name="Message" NameU="Message" Type="Shape" Master="{MASTER}""#), &format!("{cells}{sections}"))
}

fn drawing(hidden: bool) -> Vec<u8> {
    let master = shape(4, r#"<Cell N="ShapeRouteStyle" V="16"/><Cell N="ObjType" V="2"/>"#);
    VsdxBuilder::new().master(MasterSpec::new(MASTER, "Message").shapes(&master)).page(PageSpec::new(1, "Page-1").shapes(&message(hidden))).build()
}

fn rows(d: &Document, ix: u32) -> Rows {
    let page = d.pages.iter().next().expect("a page");
    let at = d.find_shape(Owner::Page(page.id), LINE).expect("the message is on the page");
    let sheet = SheetRef::Shape(at);
    let resolver = Resolver::new(d);
    let found = resolver.effective_rows(&sheet, &SectionKey::new("Geometry", Some(ix))).unwrap_or_else(|| panic!("the message has no path {ix}"));
    found
        .iter()
        .map(|row| {
            let cell = |name: &str| row.cells.iter().find(|(n, _)| n.as_str() == name).map(|(_, found)| found).unwrap();
            let number = |name: &str| cell(name).value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap();
            let formula = |name: &str| cell(name).formula.cell.and_then(|c| c.formula.text()).map(str::to_owned);
            (row.row_type.as_deref().unwrap_or_default().to_owned(), number("X"), number("Y"), formula("X"), formula("Y"))
        })
        .collect()
}

fn same_rows(got: &Rows, want: &Rows) -> bool {
    got.len() == want.len()
        && got.iter().zip(want).all(|(a, b)| a.0 == b.0 && (a.1 - b.1).abs() < 1.0e-3 && (a.2 - b.2).abs() < 1.0e-3 && a.3 == b.3 && a.4 == b.4)
}

/// The edits a person makes of such a line that move an end: turns, a flip across the way it runs (a flip along it moves no end), a drag of its end to a free place, and its
/// end cells typed.
fn edits(page: u32) -> Vec<(&'static str, &'static str, Value)> {
    let end = |x: f64, y: f64| json!({"id": LINE, "end": "end", "target": {"x": x, "y": y}, "page": page});
    let cell = |name: &str, formula: &str| json!({"id": LINE, "page": page, "cell": name, "formula": formula});
    vec![
        ("a turn of 45 degrees", "shape.rotate", json!({"ids": [LINE], "page": page, "by": 45})),
        ("a turn of 90 degrees", "shape.rotate", json!({"ids": [LINE], "page": page, "by": 90})),
        ("a half turn", "shape.rotate", json!({"ids": [LINE], "page": page, "by": 180})),
        ("a flip left to right", "shape.flip", json!({"ids": [LINE], "page": page, "axis": "horizontal"})),
        ("its end dragged farther out", "connector.reconnect", end(6.5, 5.0)),
        ("its end dragged down", "connector.reconnect", end(5.0, 3.5)),
        ("its end dragged behind its begin", "connector.reconnect", end(0.5, 5.0)),
        ("EndX typed", "sheet.set_cell", cell("EndX", "6 in")),
        ("EndY typed", "sheet.set_cell", cell("EndY", "4 in")),
        ("EndX typed in millimetres", "sheet.set_cell", cell("EndX", "170 mm")),
    ]
}

/// The misses of each edit of the message line, with its hidden path or without it: a save refused, a class the save's check found, a path read back otherwise, and an edit that
/// leaves the first path as it was (it tests nothing).
fn misses_of(hidden: bool) -> Vec<String> {
    let dir = Dir::new();
    let mut s = opened(&dir.write("message.vsdx", &drawing(hidden)));
    run(&mut s, "file.save_as", json!({"path": dir.path("message.odg")}));
    let odg = dir.read("message.odg");
    let page = doc(&opened(&dir.path("message.odg"))).pages.iter().next().expect("a page").id;
    let paths: &[u32] = if hidden { &[0, 1] } else { &[0] };
    let mut misses = Vec::new();
    for (k, (what, command, params)) in edits(page).into_iter().enumerate() {
        let what = format!("{what}{}", if hidden { "" } else { ", no hidden path" });
        let file = dir.write(&format!("edit-{k}.odg"), &odg);
        let mut s: Session = opened(&file);
        let before = rows(doc(&s), 0);
        run(&mut s, command, params);
        let now: Vec<Rows> = paths.iter().map(|ix| rows(doc(&s), *ix)).collect();
        if now.first().is_some_and(|path| same_rows(path, &before)) {
            misses.push(format!("{what}: the first path is as it was, so the case does not test the save: {before:?}"));
            continue;
        }
        match s.execute("file.save", &json!({})) {
            Err(e) => misses.push(format!("{what}: the save is refused: {e}")),
            Ok(saved) if saved["checked"]["classes"] != json!([]) => {
                misses.push(format!("{what}: the save's check found {}", saved["checked"]["classes"]))
            }
            Ok(_) => {
                let back = opened(&file);
                for (ix, want) in paths.iter().zip(&now) {
                    let got = rows(doc(&back), *ix);
                    if !same_rows(&got, want) {
                        misses.push(format!("{what}: path {ix} reads back as {got:?}, the session has {want:?}"));
                    }
                }
            }
        }
    }
    misses
}

#[test]
fn a_message_line_saved_as_odg_saves_after_each_edit_of_its_ends_and_comes_back_whole() {
    let misses: Vec<String> = [true, false].into_iter().flat_map(misses_of).collect();
    assert!(misses.is_empty(), "{}", misses.join("\n"));
}
