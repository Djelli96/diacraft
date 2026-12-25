//! A connector of an `.odg` takes no fill: the `Geometry` section the reader makes of its route has `NoFill` 1, so the fill its style
//! gives paints nothing between its bends. The fill cells stay as read: the inside of a hollow line end takes them, and a save writes them back.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, Shape, SheetRef};
use diacraft_engine::Session;
use diacraft_render::View;
use diacraft_testkit::package::{PageSpec, VsdxBuilder};
use serde_json::json;

use crate::io::formats::odgfile::odg_file::{assert_reopens_as_saved, assert_saves_again_as_no_edit, save};
use crate::run;
use crate::support::odg_build::{Dir, Drawing, content_of, id_of, open_bytes_in, open_drawing, rect};

/// The fill the connectors' styles give, which no other shape of these drawings has.
const MAGENTA: &str = "#ff00ff";

const PX_PER_INCH: f64 = 100.0;

/// The three kinds of connector that bend: its `draw:type` attribute and its path.
const KINDS: [(&str, &str); 3] = [
    ("", "M 4000 3000 L 7000 3000 7000 9000 10000 9000"),
    (" draw:type=\"curve\"", "M 4000 3000 C 8000 3000 6000 9000 10000 9000"),
    (" draw:type=\"lines\"", "M 4000 3000 L 5000 3000 9000 9000 10000 9000"),
];

const CHAINS: [Source; 3] = [Source::Own, Source::Parent, Source::Default];

/// The marker of DiaCraft's own name for line end 16, a hollow one.
const HOLLOW: &str = "<draw:marker draw:name=\"DiaCraft_20_end_20_16\" svg:viewBox=\"0 0 10 10\" svg:d=\"M 5 0 L 10 10 0 10 Z\"/>";

/// Who gives the connector its fill.
#[derive(Clone, Copy, Debug)]
enum Source {
    Own,
    Parent,
    Default,
}

/// Two rectangles that connectors are glued to: the right side of `A` is at (4 cm, 3 cm), the left side of `B` at (10 cm, 9 cm).
fn boxes() -> String {
    let named = |name: &str, id: &str, frame| {
        rect(name, frame, "").replacen("<draw:custom-shape ", &format!("<draw:custom-shape xml:id=\"{id}\" draw:id=\"{id}\" "), 1)
    };
    named("A", "a", (2.0, 2.0, 2.0, 2.0)) + &named("B", "b", (10.0, 8.0, 2.0, 2.0))
}

/// The connector `C` from `A` to `B` on the style `style`, with `route` (the attributes of its path, or none).
fn connector(style: &str, kind: &str, route: &str) -> String {
    let path = if route.is_empty() { String::new() } else { format!(" svg:d=\"{route}\" svg:viewBox=\"0 0 6001 6001\"") };
    format!(
        "<draw:connector draw:style-name=\"{style}\" draw:text-style-name=\"P1\" draw:layer=\"layout\" draw:name=\"C\"{kind} draw:start-shape=\"a\" draw:start-glue-point=\"1\" draw:end-shape=\"b\" draw:end-glue-point=\"3\" svg:x1=\"4cm\" svg:y1=\"3cm\" svg:x2=\"10cm\" svg:y2=\"9cm\"{path}><text:p/></draw:connector>"
    )
}

/// The graphic properties of a connector style whose fill is magenta.
fn filled(extra: &str) -> String {
    format!(r##"draw:fill="solid" draw:fill-color="{MAGENTA}" draw:stroke="solid" svg:stroke-color="#000000" svg:stroke-width="0.05cm"{extra}"##)
}

/// A drawing of the two boxes and `connector`, whose style `con` gets its magenta fill from `from`, with `extra` graphic properties.
fn drawing_of(from: Source, connector: &str, extra: &str) -> Drawing {
    let line = r##"draw:stroke="solid" svg:stroke-color="#000000" svg:stroke-width="0.05cm""##;
    let style = |name: &str, parent: &str, props: &str| {
        format!("<style:style style:name=\"{name}\" style:family=\"graphic\"{parent}><style:graphic-properties {props}/></style:style>")
    };
    let mut drawing = Drawing::new().page(&(boxes() + connector));
    match from {
        Source::Own => drawing.auto.push_str(&style("con", "", &filled(extra))),
        Source::Parent => {
            drawing = drawing.common(&style("Filled", "", &filled(extra)));
            drawing.auto.push_str("<style:style style:name=\"con\" style:family=\"graphic\" style:parent-style-name=\"Filled\"/>");
        }
        Source::Default => {
            drawing = drawing.common(&format!(
                "<style:default-style style:family=\"graphic\"><style:graphic-properties draw:fill=\"solid\" draw:fill-color=\"{MAGENTA}\"/></style:default-style>"
            ));
            drawing.auto.push_str(&style("con", "", &format!("{line}{extra}")));
        }
    }
    drawing
}

fn shape_of<'d>(doc: &'d Document, name: &str) -> &'d Shape {
    let id = id_of(doc, 0, name);
    doc.pages.get(0).unwrap().shapes.iter().find(|s| s.id == id).unwrap()
}

/// The number of the cell `cell` of the shape `name` as it is worked out, its own or what its styles give.
fn effective(doc: &Document, name: &str, cell: &str) -> Option<f64> {
    let page = doc.pages.get(0).unwrap().id;
    let at = doc.find_shape(Owner::Page(page), id_of(doc, 0, name))?;
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at), &CellAddr::direct(cell))?;
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number)
}

/// The `NoFill` of each `Geometry` section of the shape `name`, `None` for a section that states none.
fn no_fill(doc: &Document, name: &str) -> Vec<Option<f64>> {
    shape_of(doc, name)
        .sheet
        .sections
        .iter()
        .filter(|s| s.name.as_str() == "Geometry")
        .map(|s| s.cells.get("NoFill").and_then(|c| c.value.as_ref()?.number()))
        .collect()
}

/// The connector `C` says it takes no fill.
#[track_caller]
fn unfilled(s: &Session, name: &str, what: &str) {
    assert_eq!(no_fill(s.document().unwrap(), name), [Some(1.0)], "{what}");
}

/// The places (pixels from the page's top left, at 100 pixels an inch) the first page is painted magenta.
fn magenta(s: &Session) -> Vec<(u32, u32)> {
    let doc = s.document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    let r = crate::support::untimed::renderer().render(doc, page, &View::fit_page(doc, page, PX_PER_INCH).unwrap());
    r.rgba_premul
        .as_chunks::<4>()
        .0
        .iter()
        .enumerate()
        .filter(|(_, p)| p[0] > 180 && p[1] < 90 && p[2] > 180 && p[3] > 180)
        .map(|(at, _)| (at as u32 % r.width, at as u32 / r.width))
        .collect()
}

#[track_caller]
fn paints_no_fill(s: &Session, what: &str) {
    let painted = magenta(s);
    assert!(painted.is_empty(), "{what}: {} pixels of the fill's colour, the first at {:?}", painted.len(), painted.first());
}

#[test]
fn a_bent_curved_or_slanted_connector_takes_no_fill_whatever_style_gives_it_one() {
    for from in CHAINS {
        for (kind, route) in KINDS {
            let what = format!("{from:?}{kind}");
            let dir = Dir::new();
            let s = open_drawing(&dir, &drawing_of(from, &connector("con", kind, route), ""));
            unfilled(&s, "C", &what);
            paints_no_fill(&s, &what);
        }
    }
}

#[test]
fn a_hollow_line_end_of_a_connector_keeps_the_fill_colour_inside() {
    for from in CHAINS {
        let end = r#" draw:marker-end="DiaCraft_20_end_20_16" draw:marker-end-width="0.5cm""#;
        let dir = Dir::new();
        let s = open_drawing(&dir, &drawing_of(from, &connector("con", KINDS[0].0, KINDS[0].1), end).common(HOLLOW));
        assert_eq!(effective(s.document().unwrap(), "C", "EndArrow"), Some(16.0), "{from:?}");
        let painted = magenta(&s);
        // The end is at (10 cm, 9 cm) of the page.
        let (x, y) = (10.0 / 2.54 * PX_PER_INCH, 9.0 / 2.54 * PX_PER_INCH);
        assert!(!painted.is_empty(), "{from:?}: the inside of the hollow end has the fill's colour");
        let far: Vec<&(u32, u32)> = painted.iter().filter(|(px, py)| (f64::from(*px) - x).hypot(f64::from(*py) - y) > 40.0).collect();
        assert!(far.is_empty(), "{from:?}: only the end is painted: {} pixels away from it, the first {:?}", far.len(), far.first());
    }
}

#[test]
fn a_connector_with_no_path_takes_no_fill_before_and_after_the_router_bends_it() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing_of(Source::Own, &connector("con", "", ""), ""));
    unfilled(&s, "C", "the straight stand-in");
    let id = id_of(s.document().unwrap(), 0, "B");
    run(&mut s, "shape.move", json!({ "ids": [id], "dx": 1.0, "dy": -1.0 }));
    let rows = shape_of(s.document().unwrap(), "C").sheet.sections.iter().find(|x| x.name.as_str() == "Geometry").unwrap().rows.len();
    assert!(rows > 2, "the router bent it: {rows} rows");
    unfilled(&s, "C", "routed again");
    paints_no_fill(&s, "routed again");
}

/// A connector the file wrote no path for stands as a straight line, and an `.odg` written from the model (here by way of a `.diacraft` file) gives it none either.
#[test]
fn a_connector_of_a_file_that_wrote_no_path_is_written_with_none_from_the_model() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing_of(Source::Own, &connector("con", "", ""), ""));
    run(&mut s, "file.save_as", json!({ "path": dir.path("b.diacraft") }));
    let mut native = Session::isolated();
    run(&mut native, "file.open", json!({ "path": dir.path("b.diacraft") }));
    run(&mut native, "file.save_as", json!({ "path": dir.path("c.odg") }));
    let written = element(&content_of(&dir.read("c.odg")));
    assert_eq!(attribute(&written, "svg:d"), None, "{written}");
}

/// A `draw:line` is no connector: its section is as it was.
#[test]
fn a_drawn_line_of_a_file_keeps_its_section_as_it_was() {
    let line = "<draw:line draw:style-name=\"con\" draw:text-style-name=\"P1\" draw:layer=\"layout\" draw:name=\"L\" svg:x1=\"4cm\" svg:y1=\"3cm\" svg:x2=\"10cm\" svg:y2=\"9cm\"><text:p/></draw:line>";
    let dir = Dir::new();
    let s = open_drawing(&dir, &drawing_of(Source::Own, line, ""));
    assert_eq!(no_fill(s.document().unwrap(), "L"), [None]);
}

#[test]
fn a_file_with_bent_connectors_saved_with_no_edit_keeps_its_bytes_and_an_edit_elsewhere_leaves_them_alone() {
    for from in CHAINS {
        for (kind, route) in KINDS {
            let what = format!("{from:?}{kind}");
            let dir = Dir::new();
            let mut drawing = drawing_of(from, &connector("con", kind, route), "");
            drawing.pages = drawing.pages.replacen("</draw:page>", &(rect("Far", (14.0, 20.0, 2.0, 2.0), "") + "</draw:page>"), 1);
            let mut s = open_drawing(&dir, &drawing);
            let before = dir.read("a.odg");
            let saved = run(&mut s, "file.save", json!({}));
            assert_eq!(saved["edited"], false, "{what}: {saved}");
            assert_eq!(dir.read("a.odg"), before, "{what}");
            let far = id_of(s.document().unwrap(), 0, "Far");
            run(&mut s, "shape.move", json!({ "ids": [far], "dx": 0.5, "dy": 0.5 }));
            save(&mut s);
            assert_eq!(element(&content_of(&dir.read("a.odg"))), element(&content_of(&before)), "{what}");
        }
    }
}

/// The connector's element in `content`.
fn element(content: &str) -> String {
    let start = content.find("<draw:connector ").expect("a connector");
    let end = start + content[start..].find("</draw:connector>").expect("its end");
    content[start..end].to_owned()
}

fn attribute(text: &str, name: &str) -> Option<String> {
    let at = text.find(&format!(" {name}=\""))? + name.len() + 3;
    Some(text[at..].split('"').next()?.to_owned())
}

/// What the connector's style in `content` says of its fill, and the style it takes the rest from.
fn fill_of(content: &str) -> [Option<String>; 3] {
    let style = attribute(&element(content), "draw:style-name").expect("a style");
    let at = content.find(&format!("<style:style style:name=\"{style}\"")).unwrap_or_else(|| panic!("no style {style}: {content}"));
    let tail = &content[at..];
    let body = &tail[..tail.find("</style:style>").unwrap_or_else(|| tail.find("/>").unwrap())];
    ["draw:fill", "draw:fill-color", "style:parent-style-name"].map(|name| attribute(body, name))
}

#[test]
fn a_connector_saved_after_a_glued_box_moved_keeps_its_style_fill_and_takes_none_when_read_again() {
    for from in CHAINS {
        for (kind, route) in KINDS {
            let what = format!("{from:?}{kind}");
            let dir = Dir::new();
            let mut s = open_drawing(&dir, &drawing_of(from, &connector("con", kind, route), ""));
            let before = fill_of(&content_of(&dir.read("a.odg")));
            let id = id_of(s.document().unwrap(), 0, "B");
            run(&mut s, "shape.move", json!({ "ids": [id], "dx": 1.0, "dy": -1.0 }));
            unfilled(&s, "C", &what);
            paints_no_fill(&s, &what);
            save(&mut s);
            assert_eq!(fill_of(&content_of(&dir.read("a.odg"))), before, "{what}");
            let mut again = Session::isolated();
            run(&mut again, "file.open", json!({ "path": dir.path("a.odg") }));
            unfilled(&again, "C", &what);
            paints_no_fill(&again, &what);
            assert_reopens_as_saved(&dir, &mut s, "a.odg", 0);
            assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
        }
    }
}

#[test]
fn a_connector_of_a_file_takes_no_fill_after_undo_copy_paste_and_reroute() {
    for (kind, route) in KINDS {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &drawing_of(Source::Own, &connector("con", kind, route), ""));
        let b = id_of(s.document().unwrap(), 0, "B");
        run(&mut s, "shape.move", json!({ "ids": [b], "dx": 1.0, "dy": -1.0 }));
        run(&mut s, "edit.undo", json!({}));
        unfilled(&s, "C", "after Undo");
        let id = id_of(s.document().unwrap(), 0, "C");
        run(&mut s, "connector.reroute", json!({ "ids": [id], "mode": "freely" }));
        run(&mut s, "connector.reset", json!({ "ids": [id] }));
        unfilled(&s, "C", "after Reroute");
        run(&mut s, "edit.copy", json!({ "ids": [id] }));
        let pasted = run(&mut s, "edit.paste", json!({}));
        let doc = s.document().unwrap();
        let connectors: Vec<Vec<Option<f64>>> = doc
            .pages
            .get(0)
            .unwrap()
            .shapes
            .iter()
            .filter(|x| x.sheet.cell("BeginX").is_some())
            .map(|x| {
                let geometry = x.sheet.sections.iter().filter(|g| g.name.as_str() == "Geometry");
                geometry.map(|g| g.cells.get("NoFill").and_then(|c| c.value.as_ref()?.number())).collect()
            })
            .collect();
        assert_eq!(connectors, [[Some(1.0)], [Some(1.0)]], "{pasted}");
        paints_no_fill(&s, "after Paste");
        save(&mut s);
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({ "path": dir.path("a.odg") }));
        paints_no_fill(&again, "saved and opened again");
        assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
    }
}

#[test]
fn a_connector_of_a_file_saved_as_vsdx_is_still_not_filled() {
    for from in CHAINS {
        for (kind, route) in KINDS {
            let what = format!("{from:?}{kind}");
            let dir = Dir::new();
            let mut s = open_drawing(&dir, &drawing_of(from, &connector("con", kind, route), ""));
            run(&mut s, "file.save_as", json!({ "path": dir.path("b.vsdx") }));
            let mut again = Session::isolated();
            run(&mut again, "file.open", json!({ "path": dir.path("b.vsdx") }));
            unfilled(&again, "C", &what);
            paints_no_fill(&again, &what);
        }
    }
}

/// A connector DiaCraft makes has the flags of a route of its own, which its file carries.
#[test]
fn a_connector_diacraft_made_reopens_from_an_odg_with_the_flags_it_had() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &Drawing::new().page(&boxes()));
    let (a, b) = (id_of(s.document().unwrap(), 0, "A"), id_of(s.document().unwrap(), 0, "B"));
    let made = run(&mut s, "connector.add", json!({ "from": { "id": a }, "to": { "id": b } }));
    let flags = |doc: &Document| -> Vec<(String, Option<f64>)> {
        let shape = doc.pages.get(0).unwrap().shapes.iter().find(|x| x.sheet.cell("BeginX").is_some()).unwrap();
        let geometry = shape.sheet.sections.iter().find(|g| g.name.as_str() == "Geometry").unwrap();
        geometry.cells.iter().map(|(n, c)| (n.as_str().to_owned(), c.value.as_ref().and_then(diacraft_doc::Value::number))).collect()
    };
    let had = flags(s.document().unwrap());
    assert!(had.contains(&("NoFill".to_owned(), Some(1.0))), "{made}: {had:?}");
    save(&mut s);
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({ "path": dir.path("a.odg") }));
    assert_eq!(flags(again.document().unwrap()), had);
}

/// A `.vsdx` connector that states no `NoFill` is filled where its fill says so, and an `.odg` of it gives that back.
#[test]
fn a_connector_that_states_no_no_fill_reopens_from_an_odg_as_it_was() {
    let shape = r#"<Shape ID="1" NameU="C" Type="Shape"><Cell N="PinX" V="3" F="(BeginX+EndX)/2"/><Cell N="PinY" V="3" F="(BeginY+EndY)/2"/><Cell N="Width" V="2" F="EndX-BeginX"/><Cell N="Height" V="2" F="EndY-BeginY"/><Cell N="LocPinX" V="1" F="Width*0.5"/><Cell N="LocPinY" V="1" F="Height*0.5"/><Cell N="BeginX" V="2"/><Cell N="BeginY" V="2"/><Cell N="EndX" V="4"/><Cell N="EndY" V="4"/><Cell N="ObjType" V="2"/><Section N="Geometry" IX="0"><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="2"><Cell N="X" V="2"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="3"><Cell N="X" V="2"/><Cell N="Y" V="2"/></Row></Section></Shape>"#;
    let dir = Dir::new();
    let bytes = VsdxBuilder::new().page(PageSpec::new(1, "Page-1").shapes(shape)).build();
    let mut s = open_bytes_in(&dir, "in.vsdx", &bytes);
    assert_eq!(no_fill(s.document().unwrap(), "C"), [None]);
    run(&mut s, "file.save_as", json!({ "path": dir.path("out.odg") }));
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({ "path": dir.path("out.odg") }));
    assert_eq!(no_fill(again.document().unwrap(), "C"), [None]);
}

/// A route whose `NoFill` is not the 1 a read of its path gives rides in DiaCraft's data, and is kept when the connector is routed again.
#[test]
fn a_no_fill_of_0_in_an_odg_is_kept_when_the_connector_is_routed_again() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &Drawing::new().page(&boxes()));
    let doc = s.document().unwrap();
    let (a, b) = (id_of(doc, 0, "A"), id_of(doc, 0, "B"));
    let page = doc.pages.get(0).unwrap().id;
    let made = run(&mut s, "connector.add", json!({ "from": { "id": a }, "to": { "id": b } }));
    run(&mut s, "sheet.set_cell", json!({ "page": page, "id": made["id"], "cell": "Geometry1.NoFill", "formula": "0" }));
    save(&mut s);
    let flags = |s: &Session| -> Vec<Option<f64>> {
        let shape = s.document().unwrap().pages.get(0).unwrap().shapes.iter().find(|x| x.sheet.cell("BeginX").is_some()).unwrap();
        let geometry = shape.sheet.sections.iter().filter(|g| g.name.as_str() == "Geometry");
        geometry.map(|g| g.cells.get("NoFill").and_then(|c| c.value.as_ref()?.number())).collect()
    };
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({ "path": dir.path("a.odg") }));
    assert_eq!(flags(&again), [Some(0.0)]);
    let b = id_of(again.document().unwrap(), 0, "B");
    run(&mut again, "shape.move", json!({ "ids": [b], "dx": 1.0, "dy": -1.0 }));
    assert_eq!(flags(&again), [Some(0.0)], "routed again");
    save(&mut again);
    let mut third = Session::isolated();
    run(&mut third, "file.open", json!({ "path": dir.path("a.odg") }));
    assert_eq!(flags(&third), [Some(0.0)]);
}
