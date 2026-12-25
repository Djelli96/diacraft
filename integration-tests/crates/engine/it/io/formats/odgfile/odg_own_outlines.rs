//! A drawing DiaCraft saved as an `.odg` opens with the rows and formulas of its outlines as it saved them, saves again with no edit, and saves a turn of its shapes. The route of a
//! connector that a read of its path does not give back (a formula, a curve, a frame of the connector's own, a point off the file's grid) rides whole in DiaCraft's data, its `NoFill` with it.

use diacraft_doc::{Document, FormulaSlot};
use diacraft_engine::Session;
use diacraft_testkit::package::VsdxBuilder;
use serde_json::json;

use crate::io::formats::odgfile::odg_file::{assert_reopens_as_saved, save};
use crate::io::formats::odgfile::odg_from_vsdx::{Trip, page, rect as vsdx_box, root_style};
use crate::run;
use crate::support::odg_build::{Dir, Drawing, id_of, open_drawing};

/// One row of an outline: its kind, and each cell's name, formula and value.
type OutlineRow = (Option<String>, Vec<(String, Option<String>, Option<f64>)>);

type Point = (f64, f64);

/// Each `Geometry` section of each shape of the first page, by the shape's name: its own cells and its rows.
fn outlines(doc: &Document, only: Option<&str>) -> Vec<(String, Vec<OutlineRow>)> {
    let cells = |cells: &diacraft_doc::Cells| -> Vec<(String, Option<String>, Option<f64>)> {
        cells
            .iter()
            .map(|(name, cell)| {
                let formula = match &cell.formula {
                    FormulaSlot::Local(_) => cell.formula.text().map(str::to_owned),
                    _ => None,
                };
                (name.as_str().to_owned(), formula, cell.value.as_ref().and_then(diacraft_doc::Value::number))
            })
            .collect()
    };
    let mut out = Vec::new();
    for shape in doc.pages.get(0).unwrap().shapes.iter() {
        let name = shape.name.as_deref().unwrap_or("").to_owned();
        if only.is_some_and(|only| only != name) {
            continue;
        }
        for section in shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry") {
            let mut rows = vec![(None, cells(&section.cells))];
            rows.extend(section.rows.iter().map(|row| (row.row_type.as_deref().map(str::to_owned), cells(&row.cells))));
            out.push((name.clone(), rows));
        }
    }
    out
}

/// The outlines of `read` are those of `saved` (of the shapes named `only`, or of all): the same rows and formulas, and the same numbers within `near` inches.
#[track_caller]
fn same_outlines(saved: &Document, read: &Document, (only, near): (Option<&str>, f64), what: &str) {
    let (a, b) = (outlines(saved, only), outlines(read, only));
    assert!(!a.is_empty(), "{what}: no outline to compare");
    assert_eq!(a.len(), b.len(), "{what}: the sections: {a:#?} and {b:#?}");
    for ((name, rows), (other, read_rows)) in a.iter().zip(&b) {
        assert_eq!(name, other, "{what}");
        assert_eq!(rows.len(), read_rows.len(), "{what}: the rows of {name}: {rows:?} and {read_rows:?}");
        for ((kind, cells), (read_kind, read_cells)) in rows.iter().zip(read_rows) {
            assert_eq!(kind, read_kind, "{what}: {name}");
            let names = |cells: &[(String, Option<String>, Option<f64>)]| cells.iter().map(|(n, f, _)| (n.clone(), f.clone())).collect::<Vec<_>>();
            assert_eq!(names(cells), names(read_cells), "{what}: {name} {kind:?}: the cells and formulas");
            for ((cell, _, x), (_, _, y)) in cells.iter().zip(read_cells) {
                let same = match (x, y) {
                    (Some(x), Some(y)) => (x - y).abs() <= near,
                    _ => x == y,
                };
                assert!(same, "{what}: {name} {kind:?} {cell}: {x:?} and {y:?}");
            }
        }
    }
}

fn open(dir: &Dir, name: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": dir.path(name) }));
    s
}

/// The `End` cells and the trigger cells of a VSDX connector glued to the whole of box 1 and of box 2, at `begin` and `end`.
fn glued_ends((bx, by): Point, (ex, ey): Point) -> String {
    [
        cell("BeginX", bx, "_WALKGLUE(BegTrigger,EndTrigger,WalkPreference)"),
        cell("BeginY", by, "_WALKGLUE(BegTrigger,EndTrigger,WalkPreference)"),
        cell("EndX", ex, "_WALKGLUE(EndTrigger,BegTrigger,WalkPreference)"),
        cell("EndY", ey, "_WALKGLUE(EndTrigger,BegTrigger,WalkPreference)"),
        cell("BegTrigger", 2.0, "_XFTRIGGER(Sheet.1!EventXFMod)"),
        cell("EndTrigger", 2.0, "_XFTRIGGER(Sheet.2!EventXFMod)"),
    ]
    .concat()
}

fn cell(name: &str, value: f64, formula: &str) -> String {
    if formula.is_empty() { format!(r#"<Cell N="{name}" V="{value}"/>"#) } else { format!(r#"<Cell N="{name}" V="{value}" F="{formula}"/>"#) }
}

/// The frame of a VSDX connector from `begin` to `end`: upright, as wide and as high as its run.
fn own_frame((bx, by): Point, (ex, ey): Point) -> String {
    let (w, h) = (ex - bx, ey - by);
    [
        cell("PinX", (bx + ex) / 2.0, "GUARD((BeginX+EndX)/2)"),
        cell("PinY", (by + ey) / 2.0, "GUARD((BeginY+EndY)/2)"),
        cell("Width", w, "GUARD(EndX-BeginX)"),
        cell("Height", h, "GUARD(EndY-BeginY)"),
        cell("LocPinX", w / 2.0, "GUARD(Width*0.5)"),
        cell("LocPinY", h / 2.0, "GUARD(Height*0.5)"),
        cell("Angle", 0.0, "GUARD(0DA)"),
    ]
    .concat()
}

/// The frame a read of an `.odg` gives a connector from `begin` to `end`: along its ends, by the reader's formulas.
fn along((bx, by): Point, (ex, ey): Point) -> String {
    let length = (ex - bx).hypot(ey - by);
    [
        cell("PinX", (bx + ex) / 2.0, "(BeginX+EndX)/2"),
        cell("PinY", (by + ey) / 2.0, "(BeginY+EndY)/2"),
        cell("Width", length, "SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"),
        cell("Height", 0.0, ""),
        cell("LocPinX", length / 2.0, "Width*0.5"),
        cell("LocPinY", 0.0, "Height*0.5"),
        cell("Angle", (ey - by).atan2(ex - bx), "ATAN2(EndY-BeginY,EndX-BeginX)"),
    ]
    .concat()
}

/// A drawing of a VSDX file: box 1 that ends at `begin`, box 2 that begins at `end`, and the connector glued to the whole of each, in the frame `frame`, with its route cells (right angles)
/// and its route `rows` after a move to its begin in a section of `NoFill` 1, as a VSDX connector has them. (A 1-D shape with no route cells is written as a figure of its own, whose rows ride
/// whatever this rule says.)
fn vsdx_connector(frame: &str, (begin, end): (Point, Point), rows: &str) -> Vec<u8> {
    let connector = format!(
        concat!(
            r#"<Shape ID="3" NameU="Dynamic connector" Name="Dynamic connector" Type="Shape" LineStyle="0" FillStyle="0" TextStyle="0">{}{}"#,
            r#"<Cell N="ObjType" V="2"/><Cell N="ConFixedCode" V="3"/><Cell N="ShapeRouteStyle" V="1"/><Cell N="ConLineRouteExt" V="1"/>"#,
            r#"<Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/>"#,
            r#"<Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row>{}</Section></Shape>"#
        ),
        frame,
        glued_ends(begin, end),
        rows
    );
    let connects = concat!(
        r#"<Connect FromSheet="3" FromCell="BeginX" FromPart="9" ToSheet="1" ToCell="PinX" ToPart="3"/>"#,
        r#"<Connect FromSheet="3" FromCell="EndX" FromPart="12" ToSheet="2" ToCell="PinX" ToPart="3"/>"#
    );
    let shapes = [vsdx_box(1, begin.0 - 1.0, begin.1), vsdx_box(2, end.0 + 1.0, end.1), connector].concat();
    VsdxBuilder::new().styles(&root_style("")).page(page("", &shapes).connects(connects)).build()
}

/// A row `LineTo` to (`x`, `y`) of the frame, each with the formula given (an empty one for none).
fn line_to(ix: u32, (x, fx): (f64, &str), (y, fy): (f64, &str)) -> String {
    format!(r#"<Row T="LineTo" IX="{ix}">{}{}</Row>"#, cell("X", x, fx), cell("Y", y, fy))
}

/// **A connector of a VSDX file, saved as an `.odg`, comes back with its rows and their formulas, to the last digit**: its route rides whole in DiaCraft's data, its `NoFill` with it. A read of
/// the path lays rows along the ends, on the file's grid of 0.01 mm: rows in a frame of the connector's own stand elsewhere, a formula is lost, and an end off the grid (x 2.99 in, 75.946 mm)
/// moves every row. The check after the save names nothing, the connector opens with every row and formula, a save with no edit leaves the file as it is, and every outline of the file opens so
/// again.
#[test]
fn a_vsdx_connector_saved_as_an_odg_opens_with_its_rows_and_formulas_and_saves_again_with_no_edit() {
    let (begin, end) = ((4.0, 5.0), (6.0, 8.0));
    let bends =
        |last: (&str, &str)| [line_to(2, (1.0, ""), (0.0, "")), line_to(3, (1.0, ""), (3.0, "")), line_to(4, (2.0, last.0), (3.0, last.1))].concat();
    // Off the grid: from (2.99, 5) straight on, and with a right angle at (4.99, 5), to (6.99, 5) and (6.99, 6.5); the corner in the frame along the ends.
    let (off, straight_end, bent_end): (Point, Point, Point) = ((2.99, 5.0), (6.99, 5.0), (6.99, 6.5));
    let (dx, dy) = (bent_end.0 - off.0, bent_end.1 - off.1);
    let length = dx.hypot(dy);
    let (cos, sin) = (dx / length, dy / length);
    let corner = (2.0 * cos, -2.0 * sin);
    let cases = [
        ("a line in a frame of its own", own_frame(begin, end), (begin, end), line_to(2, (2.0, ""), (3.0, ""))),
        ("right angles in a frame of its own", own_frame(begin, end), (begin, end), bends(("", ""))),
        ("right angles whose last row follows the size", own_frame(begin, end), (begin, end), bends(("Width*1", "Height*1"))),
        ("a line off the grid", along(off, straight_end), (off, straight_end), line_to(2, (4.0, ""), (0.0, ""))),
        (
            "a right angle off the grid",
            along(off, bent_end),
            (off, bent_end),
            [line_to(2, (corner.0, ""), (corner.1, "")), line_to(3, (length, ""), (0.0, ""))].concat(),
        ),
    ];
    for (what, frame, ends, rows) in cases {
        let trip = Trip::of(&vsdx_connector(&frame, ends, &rows));
        assert_eq!(trip.classes(), Vec::<String>::new(), "{what}: the check after the save: {}", trip.said["checked"]);
        let mut first = trip.open();
        same_outlines(&trip.before, first.document().unwrap(), (Some("Dynamic connector"), 0.0), what);
        let bytes = trip.bytes();
        run(&mut first, "file.save", json!({}));
        assert!(trip.bytes() == bytes, "{what}: a save with no edit leaves the file as it is");
        same_outlines(first.document().unwrap(), trip.open().document().unwrap(), (None, 0.0), what);
    }
}

/// A rectangle and an ellipse of another program's file, saved as a new `.odg` by DiaCraft, open, turn and save into that file, and the file opens as saved.
#[test]
fn a_rectangle_and_an_ellipse_diacraft_saved_turn_and_save_again() {
    let shapes = r#"<draw:rect draw:style-name="gr1" draw:text-style-name="P1" draw:layer="layout" draw:name="R" svg:x="2cm" svg:y="2cm" svg:width="4cm" svg:height="2cm"><text:p/></draw:rect><draw:ellipse draw:style-name="gr1" draw:text-style-name="P1" draw:layer="layout" draw:name="E" svg:x="8cm" svg:y="2cm" svg:width="4cm" svg:height="2cm"><text:p/></draw:ellipse>"#;
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &Drawing::new().page(shapes));
    run(&mut s, "file.save_as", json!({ "path": dir.path("b.odg") }));
    let mut t = open(&dir, "b.odg");
    same_outlines(s.document().unwrap(), t.document().unwrap(), (None, 1e-9), "opened");
    let doc = t.document().unwrap();
    let ids = [id_of(doc, 0, "R"), id_of(doc, 0, "E")];
    run(&mut t, "shape.rotate", json!({ "ids": ids, "angle": 30 }));
    assert_eq!(save(&mut t)["edited"], true);
    assert_reopens_as_saved(&dir, &mut t, "b.odg", 0);
}
