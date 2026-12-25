//! **A pattern's default under a theme**, drawn: a master's `THEMEVAL("FillPattern",d)` and
//! `THEMEVAL("LinePattern",d)` give `d` on a themed instance, so a box the master leaves unfilled shows what lies behind it, and its dashes are the
//! master's own. Its colours still follow the theme.
//!
//! The theme is the composed one of `diacraft_testkit::theme`: fill entry 2 is the shape's colour, shaded (`#1b3754` for `QuickStyleFillColor` 2), with
//! fill pattern 1, and line entry 2 has line pattern 9.

use diacraft_doc::{Cell, CellAddr, Document, Owner, ShapeRef, SheetRef, Value};
use diacraft_render::{CellValue, read_cell};
use diacraft_testkit::build::{MasterBuilder, ShapeBuilder};
use diacraft_testkit::theme::ThemeXml;

use crate::support::*;

const FIVE: [&str; 5] = ["ThemeIndex", "ColorSchemeIndex", "EffectSchemeIndex", "ConnectorSchemeIndex", "FontSchemeIndex"];

/// What the instance's fill colour is under the theme: the shade of accent 1.
const THEME_FILL: (u8, u8, u8) = (0x1b, 0x37, 0x54);

fn call(formula: &str, cached: &str) -> Cell {
    Cell::with_formula(formula, Some(Value::from_text(cached)))
}

fn direct(name: &str) -> CellAddr {
    CellAddr::direct(name)
}

/// A themed page: a red box under an instance (`ID` 1) at (1, 1) of a 2 by 1 inch master shape that selects the page's theme and holds
/// `THEMEVAL("FillPattern",pattern)`, `THEMEVAL("LinePattern",10)` and `THEMEVAL("FillColor",...)`.
fn drawing(pattern: &str) -> Document {
    let master_shape = FIVE.iter().fold(rect(5, 0.0, 0.0, 2.0, 1.0), |sb, n| sb.cell(n, "65534"));
    let master_shape = [("QuickStyleFillColor", "2"), ("QuickStyleFillMatrix", "2"), ("QuickStyleLineColor", "3"), ("QuickStyleLineMatrix", "2")]
        .iter()
        .fold(master_shape, |sb, (n, v)| sb.cell(n, v))
        .set(direct("FillPattern"), call(&format!("THEMEVAL(\"FillPattern\",{pattern})"), pattern))
        .set(direct("LinePattern"), call("THEMEVAL(\"LinePattern\",10)", "10"))
        .set(direct("FillForegnd"), call("THEMEVAL(\"FillColor\",RGB(0,255,0))", "#00ff00"))
        .cell("FillBkgnd", "#ffffff")
        .cell("LineWeight", "0.05");
    let master = FIVE.iter().fold(MasterBuilder::new(), |m, n| m.cell(n, "40")).shape(master_shape);
    let instance = ShapeBuilder::new(1).master(1).cell("PinX", "1").cell("PinY", "1");
    let behind = rect(2, 0.5, 0.5, 3.0, 2.0).cell("FillForegnd", "#ff0000").cell("LinePattern", "0");
    let page = FIVE.iter().fold(page(4.0, 3.0), |p, n| p.cell(n, "40")).shape(behind).shape(instance);
    let mut doc = base().master(1, master).page(1, page).build();
    doc.themes.push(ThemeXml::default().part());
    doc
}

#[test]
fn a_box_its_master_leaves_unfilled_shows_what_lies_behind_it_under_a_theme() {
    let doc = drawing("0");
    // The first place of the page holds the red box, so the instance is the second.
    let instance = SheetRef::Shape(ShapeRef::top(Owner::Page(1), 1));
    assert_eq!(read_cell(&doc, &instance, &direct("FillPattern")), CellValue::Num(0.0));
    assert_eq!(read_cell(&doc, &instance, &direct("LinePattern")), CellValue::Num(10.0));
    match read_cell(&doc, &instance, &direct("FillForegnd")) {
        CellValue::Color(c) => assert_eq!((c.r, c.g, c.b), THEME_FILL, "the colour follows the theme"),
        other => panic!("{other:?}"),
    }
    let pic = draw(&doc);
    assert!(pic.is_red(2.0, 1.5), "the red box behind: {:?}", pic.at(2.0, 1.5));
}

#[test]
fn a_masters_own_gradient_and_solid_patterns_are_painted_in_the_theme_colour() {
    // Pattern 28 is a gradient from the fill colour at the top to the ground (white) at the bottom.
    let pic = draw(&drawing("28"));
    let (top, bottom) = (pic.at(2.0, 1.9), pic.at(2.0, 1.1));
    assert!(top[0] < 100 && top[2] < 140, "the theme's colour at the top: {top:?}");
    assert!(bottom[0] > 180 && bottom[2] > 180, "white at the bottom: {bottom:?}");
    // Pattern 1 is a solid fill in the theme's colour.
    let pic = draw(&drawing("1"));
    assert!(pic.is(2.0, 1.5, THEME_FILL, 3), "{:?}", pic.at(2.0, 1.5));
}

/// What the pattern cells of a shape's own read, on a themed page: each holds its formula beside the marker.
fn own_patterns(fill: &str, line: &str) -> (CellValue, CellValue) {
    let shape = FIVE.iter().fold(rect(1, 1.0, 1.0, 2.0, 1.0), |sb, n| sb.cell(n, "65534"));
    let shape = shape
        .cell("QuickStyleFillMatrix", "2")
        .cell("QuickStyleLineMatrix", "2")
        .set(direct("FillPattern"), call(fill, "Themed"))
        .set(direct("LinePattern"), call(line, "Themed"));
    let page = FIVE.iter().fold(page(4.0, 3.0), |p, n| p.cell(n, "40")).shape(shape);
    let mut doc = base().page(1, page).build();
    doc.themes.push(ThemeXml::default().part());
    let sheet = SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0));
    (read_cell(&doc, &sheet, &direct("FillPattern")), read_cell(&doc, &sheet, &direct("LinePattern")))
}

#[test]
fn a_shapes_own_call_with_a_default_is_worked_out_to_the_default() {
    let kept = own_patterns("THEMEVAL(\"FillPattern\",0)", "THEMEVAL(\"LinePattern\",10)");
    assert_eq!(kept, (CellValue::Num(0.0), CellValue::Num(10.0)));
    // Without a default the theme's own patterns stand.
    let themed = own_patterns("THEMEVAL(\"FillPattern\")", "THEMEVAL(\"LinePattern\")");
    assert_eq!(themed, (CellValue::Num(1.0), CellValue::Num(9.0)));
}
