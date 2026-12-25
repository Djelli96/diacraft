//! **A pattern's default under a theme**, in the commands: a box whose master holds
//! `THEMEVAL("FillPattern",0)` and `THEMEVAL("LinePattern",10)` stays unfilled and keeps its dashes whatever theme or variant the page takes, in the
//! Format Shape pane, the ShapeSheet window and the files saved. A Quick Style or a fill given by hand shows that fill.

use std::sync::atomic::{AtomicUsize, Ordering};

use diacraft_doc::{Cell, CellAddr, Document, Owner, RowKey, Value};
use diacraft_engine::Session;
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use diacraft_testkit::theme::ThemeXml;
use serde_json::{Value as Json, json};

use crate::draw::copy::clip_shapes::{fragment_of, paste_from};
use crate::{blank_session, run};

const FIVE: [&str; 5] = ["ThemeIndex", "ColorSchemeIndex", "EffectSchemeIndex", "ConnectorSchemeIndex", "FontSchemeIndex"];

/// A scratch folder under `TMPDIR`, removed on drop.
struct Dir(std::path::PathBuf);

impl Dir {
    fn new() -> Dir {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir =
            std::env::temp_dir().join(format!("diacraft-engine-pattern-default-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir_all(&dir).unwrap();
        Dir(dir)
    }

    fn path(&self, name: &str) -> String {
        self.0.join(name).to_str().unwrap().to_owned()
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn call(formula: &str, cached: &str) -> Cell {
    Cell::with_formula(formula, Some(Value::from_text(cached)))
}

/// A closed rectangle of 2 by 1 inches.
fn boxed(sb: ShapeBuilder) -> ShapeBuilder {
    [("MoveTo", 0.0, 0.0), ("LineTo", 2.0, 0.0), ("LineTo", 2.0, 1.0), ("LineTo", 0.0, 1.0), ("LineTo", 0.0, 0.0)].iter().enumerate().fold(
        sb,
        |sb, (ix, (kind, x, y))| {
            let key = RowKey::Ix(ix as u32);
            sb.row_type("Geometry", Some(0), key.clone(), kind).row_cell("Geometry", Some(0), key.clone(), "X", &f64::to_string(x)).row_cell(
                "Geometry",
                Some(0),
                key,
                "Y",
                &f64::to_string(y),
            )
        },
    )
}

/// A themed page with two instances (`ID` 1 and 3) of one master box that leaves itself unfilled and dashed by calls with a default.
fn drawing() -> Document {
    let master_shape = boxed(ShapeBuilder::new(5).cell("Width", "2").cell("Height", "1").cell("LocPinX", "0").cell("LocPinY", "0"));
    let master_shape = FIVE.iter().fold(master_shape, |sb, n| sb.cell(n, "65534"));
    let master_shape = [("QuickStyleFillColor", "2"), ("QuickStyleFillMatrix", "2"), ("QuickStyleLineColor", "3"), ("QuickStyleLineMatrix", "2")]
        .iter()
        .fold(master_shape, |sb, (n, v)| sb.cell(n, v))
        .set(CellAddr::direct("FillPattern"), call("THEMEVAL(\"FillPattern\",0)", "0"))
        .set(CellAddr::direct("LinePattern"), call("THEMEVAL(\"LinePattern\",10)", "10"))
        .set(CellAddr::direct("FillForegnd"), call("THEMEVAL(\"FillColor\",RGB(0,255,0))", "#00ff00"));
    let master = FIVE.iter().fold(MasterBuilder::new(), |m, n| m.cell(n, "40")).shape(master_shape);
    let instance = |id: u32, y: &str| ShapeBuilder::new(id).master(1).cell("PinX", "1").cell("PinY", y);
    let page = [("PageWidth", "8.5"), ("PageHeight", "11"), ("PageScale", "1"), ("DrawingScale", "1")]
        .iter()
        .chain(FIVE.map(|n| (n, "40")).iter())
        .fold(PageBuilder::new(), |p, (n, v)| p.cell(n, v))
        .shape(instance(1, "2"))
        .shape(instance(3, "5"));
    let root = DocBuilder::new().root(|r| {
        [
            ("FillPattern", "1"),
            ("FillForegnd", "#ffffff"),
            ("FillBkgnd", "#000000"),
            ("LinePattern", "1"),
            ("LineColor", "#000000"),
            ("LineWeight", "0.01"),
        ]
        .iter()
        .fold(r, |r, (n, v)| r.cell(n, v))
    });
    let mut doc = root.master(1, master).page(1, page).build();
    doc.themes.push(ThemeXml::default().part());
    doc
}

fn session() -> Session {
    let mut s = blank_session();
    let doc = drawing();
    s.edit("build", |d| {
        *d = doc;
        Ok(())
    })
    .unwrap();
    s
}

fn formatting(s: &mut Session, id: u32) -> Json {
    run(s, "shape.formatting", json!({"ids": [id], "page": 1}))["shapes"][0].clone()
}

/// The box as the Format Shape pane and the ShapeSheet window give it: unfilled, its line in pattern 10, and no pattern cell of its own.
#[track_caller]
fn assert_the_masters_patterns(s: &mut Session, when: &str) {
    let look = formatting(s, 1);
    assert_eq!((look["fill"].as_str(), look["fill_pattern"].as_u64(), look["pattern"].as_u64()), (Some("none"), Some(0), Some(10)), "{when}: {look}");
    for (name, want) in [("FillPattern", 0.0), ("LinePattern", 10.0)] {
        let cell = run(s, "sheet.cell", json!({"id": 1, "page": 1, "cell": name}));
        assert_eq!(cell["value"].as_f64(), Some(want), "{when}: {name}: {cell}");
    }
    let doc = s.document().unwrap();
    let shape = doc.shape(&doc.find_shape(Owner::Page(1), 1).unwrap()).unwrap();
    assert!(shape.sheet.cell("FillPattern").is_none() && shape.sheet.cell("LinePattern").is_none(), "{when}: the instance holds none of its own");
}

#[test]
fn a_theme_applied_and_a_variant_leave_the_patterns_the_master_gives() {
    let mut s = session();
    assert_the_masters_patterns(&mut s, "with the file's theme");
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    assert_the_masters_patterns(&mut s, "after another theme");
    run(&mut s, "theme.variant", json!({"variant": 2}));
    assert_the_masters_patterns(&mut s, "after a variant");
}

#[test]
fn a_quick_style_or_a_fill_given_by_hand_afterwards_shows_that_fill() {
    let mut s = session();
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    run(&mut s, "shape.quick_style", json!({"ids": [1], "page": 1, "row": 2, "column": 2}));
    let styled = formatting(&mut s, 1);
    assert!(styled["fill_pattern"].as_u64() != Some(0) && styled["fill"].as_str() != Some("none"), "a Quick Style fills the box: {styled}");
    run(&mut s, "shape.format", json!({"ids": [3], "page": 1, "fill": "#00ff00"}));
    let filled = formatting(&mut s, 3);
    assert_eq!((filled["fill"].as_str(), filled["fill_pattern"].as_u64()), (Some("#00ff00"), Some(1)), "{filled}");
}

#[test]
fn the_files_saved_from_a_themed_box_keep_it_unfilled_and_dashed() {
    let dir = Dir::new();
    let mut s = session();
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    // The theme's fill colour for the box, which a painted fill would be drawn in.
    let fill = run(&mut s, "sheet.cell", json!({"id": 1, "page": 1, "cell": "FillForegnd"}))["value"].as_str().unwrap().to_ascii_lowercase();
    run(&mut s, "file.export", json!({"path": dir.path("page.svg")}));
    let svg = std::fs::read_to_string(dir.path("page.svg")).unwrap().to_ascii_lowercase();
    assert!(!svg.contains(&format!("fill=\"{fill}\"")), "no box is filled with {fill} in the SVG");
    run(&mut s, "file.export", json!({"path": dir.path("page.drawio")}));
    let drawio = std::fs::read_to_string(dir.path("page.drawio")).unwrap();
    assert_eq!(drawio.matches("fillColor=none").count(), 2, "{drawio}");
    run(&mut s, "file.save_as", json!({"path": dir.path("page.odg")}));
    let mut opened = Session::isolated();
    run(&mut opened, "file.open", json!({"path": dir.path("page.odg")}));
    let look = formatting(&mut opened, 1);
    assert_eq!((look["fill"].as_str(), look["pattern"].as_u64()), (Some("none"), Some(10)), "after .odg: {look}");
}

/// A themed page with two boxes that hold the calls in cells of their own, beside numbers a file saved: shape 1 names a default, shape 2 none.
fn own_drawing() -> Session {
    let own = |id: u32, fill: &str, line: &str| {
        let box_of = |sb: ShapeBuilder, (n, v): &(&str, &str)| sb.cell(n, v);
        let sb = boxed(ShapeBuilder::new(id));
        let sb = [("PinX", "1"), ("PinY", "2"), ("Width", "2"), ("Height", "1"), ("LocPinX", "0"), ("LocPinY", "0")].iter().fold(sb, box_of);
        let sb = [("QuickStyleFillMatrix", "2"), ("QuickStyleLineMatrix", "2")].iter().fold(sb, box_of);
        let sb = FIVE.iter().fold(sb, |sb, n| sb.cell(n, "65534"));
        sb.set(CellAddr::direct("FillPattern"), call(fill, "0")).set(CellAddr::direct("LinePattern"), call(line, "10"))
    };
    let page = [("PageWidth", "8.5"), ("PageHeight", "11"), ("PageScale", "1"), ("DrawingScale", "1")]
        .iter()
        .chain(FIVE.map(|n| (n, "40")).iter())
        .fold(PageBuilder::new(), |p, (n, v)| p.cell(n, v))
        .shape(own(1, "THEMEVAL(\"FillPattern\",0)", "THEMEVAL(\"LinePattern\",10)"))
        .shape(own(2, "THEMEVAL(\"FillPattern\")", "THEMEVAL(\"LinePattern\")"));
    let mut doc = DocBuilder::new().page(1, page).build();
    doc.themes.push(ThemeXml::default().part());
    let mut s = blank_session();
    s.edit("build", |d| {
        *d = doc;
        Ok(())
    })
    .unwrap();
    s
}

#[test]
fn a_boxs_own_calls_keep_their_defaults_when_the_page_is_worked_out_again() {
    let mut s = own_drawing();
    run(&mut s, "theme.variant", json!({"variant": 1}));
    let number = |s: &mut Session, id: u32, name: &str| run(s, "sheet.cell", json!({"id": id, "page": 1, "cell": name}))["value"].as_f64();
    assert_eq!((number(&mut s, 1, "FillPattern"), number(&mut s, 1, "LinePattern")), (Some(0.0), Some(10.0)));
    // Without a default the theme's patterns are written in place of the numbers saved.
    assert_eq!((number(&mut s, 2, "FillPattern"), number(&mut s, 2, "LinePattern")), (Some(1.0), Some(9.0)));
}

#[test]
fn a_box_pasted_into_a_drawing_with_another_theme_stays_unfilled_and_dashed() {
    let mut s = session();
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    run(&mut s, "edit.copy", json!({"ids": [1]}));
    let fragment = fragment_of(&s);
    let mut other = blank_session();
    run(&mut other, "theme.apply", json!({"theme": "fernwood"}));
    let pasted = paste_from(&mut other, &fragment);
    let look = run(&mut other, "shape.formatting", json!({"ids": pasted["ids"], "page": pasted["page"]}))["shapes"][0].clone();
    assert_eq!((look["fill"].as_str(), look["fill_pattern"].as_u64(), look["pattern"].as_u64()), (Some("none"), Some(0), Some(10)), "{look}");
}
