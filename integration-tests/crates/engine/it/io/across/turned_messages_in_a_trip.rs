//! A message a lifeline sends to itself, as a VSDX file of another program holds it, saved as `.odg`, turned and saved again: the turn draws its straight path anew between its ends,
//! and its bracket follows by its formulas. The `.odg` holds it as a connector, whose element draws its route alone, so the bracket rides in DiaCraft's data and the
//! save goes through, the path and the bracket coming back as the session has them.

use diacraft_doc::{Document, Owner, Resolver, SectionKey, SheetRef};
use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape_with};
use serde_json::json;

use crate::draw::shapes::edit::doc;
use crate::draw::shapes::edit_foreign::box_master;
use crate::run;
use crate::support::native_common::{Dir, opened};

/// The number of the lifeline's master: a box with a connection point at the middle of each side (0 right, 1 left, 2 top, 3 bottom).
const BOX: u32 = 7;

/// The lifeline's `ID`, its centre and its size (the master's, 2 in by 1 in).
const LIFELINE: (u32, (f64, f64)) = (10, (3.0, 5.0));

/// The message's `ID`, the run down from its begin to its end, and its fixed width.
const MESSAGE: u32 = 20;
const DOWN: f64 = 1.312;
const WIDTH: f64 = 0.25;

/// A row of a path, its `X` and `Y` each a number or a number with its formula.
fn row(kind: &str, ix: u32, x: (f64, Option<&str>), y: (f64, Option<&str>)) -> String {
    let cell = |name: &str, (v, f): (f64, Option<&str>)| match f {
        Some(f) => format!(r#"<Cell N="{name}" V="{v}" F="{f}"/>"#),
        None => format!(r#"<Cell N="{name}" V="{v}"/>"#),
    };
    format!(r#"<Row T="{kind}" IX="{ix}">{}{}</Row>"#, cell("X", x), cell("Y", y))
}

/// The message as the other program writes it: one-dimensional and centre to centre, its begin glued to the lifeline's bottom point and its end free below it, its height the rise
/// of its ends and its width fixed, a straight path of numbers down the middle of its box, a bracket whose rows follow the path's by formulas, and a label on a control point.
fn message() -> String {
    let (x, top) = (LIFELINE.1.0, LIFELINE.1.1 - 0.5);
    let (bottom, rise, middle) = (top - DOWN, -DOWN, WIDTH / 2.0);
    let glued = "PAR(PNT(Sheet.10!Connections.X4,Sheet.10!Connections.Y4))";
    let cells = format!(
        r##"<Cell N="PinX" V="{x}" F="GUARD((BeginX+EndX)/2)"/><Cell N="PinY" V="{pin_y}" F="GUARD((BeginY+EndY)/2)"/>
<Cell N="Width" V="{WIDTH}" F="GUARD(0.25IN)"/><Cell N="Height" V="{rise}" F="GUARD(EndY-BeginY)"/>
<Cell N="LocPinX" V="{middle}" F="GUARD(Width*0.5)"/><Cell N="LocPinY" V="{half}" F="GUARD(Height*0.5)"/><Cell N="Angle" V="0" F="GUARD(0DA)"/>
<Cell N="BeginX" V="{x}" F="{glued}"/><Cell N="BeginY" V="{top}" F="{glued}"/><Cell N="EndX" V="{x}"/><Cell N="EndY" V="{bottom}"/>
<Cell N="ObjType" V="2"/><Cell N="LinePattern" V="1"/><Cell N="LineColor" V="#000000"/><Cell N="LineWeight" V="0.01"/><Cell N="ShapeRouteStyle" V="16"/>
<Cell N="TxtPinX" V="{label_x}" F="Controls.TextPosition"/><Cell N="TxtPinY" V="{half}" F="Controls.TextPosition.Y"/>"##,
        pin_y = (top + bottom) / 2.0,
        half = rise / 2.0,
        label_x = middle + 0.3,
    );
    let control = format!(
        r#"<Section N="Control"><Row N="TextPosition"><Cell N="X" V="{lx}"/><Cell N="Y" V="{half}"/><Cell N="XDyn" V="{lx}" F="Controls.TextPosition"/>
<Cell N="YDyn" V="{half}" F="Controls.TextPosition.Y"/><Cell N="XCon" V="0"/><Cell N="YCon" V="0"/><Cell N="CanGlue" V="0"/></Row></Section>"#,
        lx = middle + 0.3,
        half = rise / 2.0,
    );
    let path = [row("MoveTo", 1, (middle, None), (0.0, None)), row("LineTo", 2, (middle, None), (rise, None))].concat();
    let bracket = [
        row("MoveTo", 1, (middle, Some("Geometry1.X1")), (0.0, Some("Geometry1.Y1"))),
        row("LineTo", 2, (middle + 0.2, Some("Geometry1.X1+0.2IN")), (0.0, Some("Geometry1.Y1"))),
        row("LineTo", 3, (middle + 0.2, Some("Geometry1.X2+0.2IN")), (rise, Some("Geometry1.Y2"))),
        row("LineTo", 4, (middle, Some("Geometry1.X2")), (rise, Some("Geometry1.Y2"))),
    ]
    .concat();
    let section = |ix: u32, rows: &str| format!(r#"<Section N="Geometry" IX="{ix}"><Cell N="NoFill" V="1"/>{rows}</Section>"#);
    let inner = format!("{cells}{control}{}{}<Text>call()</Text>", section(0, &path), section(1, &bracket));
    shape_with(MESSAGE, r#" Name="Self message" NameU="Self message" Type="Shape""#, &inner)
}

fn drawing() -> Vec<u8> {
    let (id, (x, y)) = LIFELINE;
    let lifeline = shape_with(id, &format!(r#" Master="{BOX}""#), &format!(r#"<Cell N="PinX" V="{x}"/><Cell N="PinY" V="{y}"/>"#));
    let connect = r#"<Connect FromSheet="20" FromCell="BeginX" FromPart="9" ToSheet="10" ToCell="Connections.X4" ToPart="103"/>"#;
    VsdxBuilder::new()
        .master(MasterSpec::new(BOX, "Box").shapes(&box_master()))
        .page(PageSpec::new(1, "Page-1").shapes(&format!("{lifeline}{}", message())).connects(connect))
        .build()
}

/// The rows of the message's path `ix` on the first page, (row type, X, Y) as numbers, and the formulas of the bracket's.
fn rows(d: &Document, ix: u32) -> Vec<(String, f64, f64, Option<String>)> {
    let page = d.pages.iter().next().expect("a page");
    let at = d.find_shape(Owner::Page(page.id), MESSAGE).expect("the message is on the page");
    let sheet = SheetRef::Shape(at);
    let resolver = Resolver::new(d);
    let key = SectionKey::new("Geometry", Some(ix));
    let found = resolver.effective_rows(&sheet, &key).unwrap_or_else(|| panic!("the message has no path {ix}"));
    found
        .iter()
        .map(|row| {
            let cell = |name: &str| row.cells.iter().find(|(n, _)| n.as_str() == name).map(|(_, found)| found).unwrap();
            let number = |name: &str| cell(name).value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap();
            let formula = cell("X").formula.cell.and_then(|c| c.formula.text()).map(str::to_owned);
            (row.row_type.as_deref().unwrap_or_default().to_owned(), number("X"), number("Y"), formula)
        })
        .collect()
}

fn assert_same_rows(got: &[(String, f64, f64, Option<String>)], want: &[(String, f64, f64, Option<String>)], what: &str) {
    let same = got.len() == want.len()
        && got.iter().zip(want).all(|(a, b)| a.0 == b.0 && (a.1 - b.1).abs() < 1.0e-3 && (a.2 - b.2).abs() < 1.0e-3 && a.3 == b.3);
    assert!(same, "{what}: {got:?}, want {want:?}");
}

/// The drawing opened from its `.odg`, with the message turned by `by` degrees.
fn turned(dir: &Dir, by: f64) -> Session {
    let mut s = opened(&dir.write("message.vsdx", &drawing()));
    run(&mut s, "file.save_as", json!({"path": dir.path("message.odg")}));
    let mut s = opened(&dir.path("message.odg"));
    let page = doc(&s).pages.iter().next().expect("a page").id;
    run(&mut s, "shape.rotate", json!({"ids": [MESSAGE], "page": page, "by": by}));
    s
}

#[test]
fn a_message_to_itself_turned_after_an_odg_trip_saves_and_comes_back_with_its_path_drawn_anew() {
    let dir = Dir::new();
    let mut s = turned(&dir, 180.0);
    let (path, bracket) = (rows(doc(&s), 0), rows(doc(&s), 1));
    let (top, bottom) = (path.first().expect("a first row").2, path.last().expect("a last row").2);
    assert!(top < bottom, "the half turn runs the message up, and its path is drawn anew from its begin to its end: {path:?}");
    let saved = s.execute("file.save", &json!({})).unwrap_or_else(|e| panic!("the .odg save after the turn: {e}"));
    assert_eq!(saved["checked"]["classes"], json!([]), "what the save's own check found lost: {saved}");
    let back = opened(&dir.path("message.odg"));
    assert_same_rows(&rows(doc(&back), 0), &path, "the path read back");
    assert_same_rows(&rows(doc(&back), 1), &bracket, "the bracket read back");
}

#[test]
fn a_message_to_itself_turned_by_a_quarter_after_an_odg_trip_saves() {
    let dir = Dir::new();
    let mut s = turned(&dir, 90.0);
    let bracket = rows(doc(&s), 1);
    s.execute("file.save", &json!({})).unwrap_or_else(|e| panic!("the .odg save after the quarter turn: {e}"));
    assert_same_rows(&rows(doc(&opened(&dir.path("message.odg"))), 1), &bracket, "the bracket read back");
}
