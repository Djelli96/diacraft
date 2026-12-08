//! A connector's end glued to another connector or a line, in `.odg` files (the owner's rulings
//! Q-CG1 and Q-CG2 of 2026-12-05, both as the spec is written).
//!
//! * A line DiaCraft draws is written as a custom shape whose glue points hold the added row, and a `draw:line` of a file that is saved in place gets the row as a `draw:glue-point` in
//!   LibreOffice's own form.
//! * An end glued to a connector DiaCraft wrote is written free at the place DiaCraft draws it, with no `draw:end-shape`, and the glue rides in DiaCraft's data: read again, the end
//!   is glued while the markup still puts it where the glue does, and free at the markup's place when another program moved it.
//! * An end whose `draw:end-shape` names a `draw:connector` (LibreOffice's own connector-to-connector glue) reads as point glue to a row added on that connector at the place the file
//!   draws the end.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SectionKey, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::connection_points;
use serde_json::json;

use crate::edit::{drop_shape, id_of as made_id};
use crate::odg_build::{Dir, Drawing, content_of, id_of, open_bytes_in, open_drawing};
use crate::{blank_session, run};

type P = (f64, f64);

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-4
}

fn near_point(a: P, b: P) -> bool {
    near(a.0, b.0) && near(a.1, b.1)
}

fn rectangle(name: &str, id: &str, (x, y, w, h): (f64, f64, f64, f64)) -> String {
    format!(
        r#"<draw:rect draw:style-name="gr1" draw:text-style-name="P1" draw:layer="layout" draw:name="{name}" xml:id="{id}" draw:id="{id}" svg:width="{w}cm" svg:height="{h}cm" svg:x="{x}cm" svg:y="{y}cm"><text:p/></draw:rect>"#
    )
}

/// A straight connector called `name` with the ids `id`, glued as `glue` says (verbatim), from (`x1`, `y1`) to (`x2`, `y2`) cm from the page's top left.
fn connector(name: &str, id: &str, glue: &str, (x1, y1, x2, y2): (f64, f64, f64, f64)) -> String {
    format!(
        r#"<draw:connector draw:style-name="gr1" draw:text-style-name="P1" draw:layer="layout" draw:name="{name}" xml:id="{id}" draw:id="{id}" draw:type="line" {glue} svg:x1="{x1}cm" svg:y1="{y1}cm" svg:x2="{x2}cm" svg:y2="{y2}cm" svg:d="M {} {} L {} {}" svg:viewBox="0 0 {} {}"><text:p/></draw:connector>"#,
        x1 * 1000.0,
        y1 * 1000.0,
        x2 * 1000.0,
        y2 * 1000.0,
        (x2 * 1000.0).max(x1 * 1000.0) + 1.0,
        (y2 * 1000.0).max(y1 * 1000.0) + 1.0
    )
}

fn line(name: &str, id: &str, (x1, y1, x2, y2): (f64, f64, f64, f64)) -> String {
    format!(
        r#"<draw:line draw:style-name="gr1" draw:text-style-name="P1" draw:layer="layout" draw:name="{name}" xml:id="{id}" draw:id="{id}" svg:x1="{x1}cm" svg:y1="{y1}cm" svg:x2="{x2}cm" svg:y2="{y2}cm"><text:p/></draw:line>"#
    )
}

/// The `Connect` rows of the first page by the shapes' names: (connector, end, target, part).
fn glue_by_name(d: &Document) -> Vec<(String, &'static str, String, u32)> {
    let page = d.pages.get(0).unwrap();
    let name = |id: u32| page.shapes.iter().find(|s| s.id == id).and_then(|s| s.name_u.as_deref()).unwrap_or("?").to_owned();
    let mut list: Vec<(String, &'static str, String, u32)> = page
        .connects
        .iter()
        .map(|c| {
            (
                name(c.from_sheet),
                if c.from_cell.as_deref().is_some_and(|f| f.starts_with("Begin")) { "begin" } else { "end" },
                name(c.to_sheet),
                c.to_part.unwrap_or(0),
            )
        })
        .collect();
    list.sort();
    list
}

/// What a cell directly under shape `id` of the first page is, by inheritance: an `.odg` drawing's first page is not numbered 1.
fn num(d: &Document, id: u32, cell: &str) -> f64 {
    let at = d.find_shape(Owner::Page(d.pages.get(0).unwrap().id), id).unwrap_or_else(|| panic!("no shape {id} on the first page"));
    let found = Resolver::new(d).resolve(&SheetRef::Shape(at), &CellAddr::direct(cell)).unwrap_or_else(|| panic!("shape {id} has no {cell}"));
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap_or_else(|| panic!("shape {id}: {cell} holds no number"))
}

fn end_at(d: &Document, id: u32, which: &str) -> P {
    (num(d, id, &format!("{which}X")), num(d, id, &format!("{which}Y")))
}

/// The connection points of shape `id` on the first page, on the page in the drawing's units.
fn points_of(d: &Document, id: u32) -> Vec<(u32, P)> {
    let page = d.pages.get(0).unwrap().id;
    connection_points(d, page, id).into_iter().map(|p| (p.index, (p.x, p.y))).collect()
}

fn cell_formula(d: &Document, id: u32, name: &str) -> Option<String> {
    let at = d.find_shape(Owner::Page(d.pages.get(0).unwrap().id), id).unwrap();
    Resolver::new(d)
        .resolve(&SheetRef::Shape(at), &CellAddr::direct(name))
        .and_then(|f| f.value.cell.and_then(|c| c.formula.text().map(str::to_owned)))
}

/// Whether the row `ix` of shape `id` holds plain values in `X` and `Y`.
fn row_is_plain(d: &Document, id: u32, ix: u32) -> bool {
    let at = d.find_shape(Owner::Page(d.pages.get(0).unwrap().id), id).unwrap();
    let rows = Resolver::new(d).effective_rows(&SheetRef::Shape(at), &SectionKey::new("Connection", None)).unwrap_or_default();
    rows.iter().filter(|row| matches!(&row.key, diacraft_doc::RowKey::Ix(i) if *i == ix)).all(|row| {
        ["X", "Y"].iter().all(|name| {
            row.cells.iter().find(|(n, _)| n.as_str() == *name).is_some_and(|(_, r)| r.value.cell.is_some_and(|c| c.formula.text().is_none()))
        })
    })
}

/// The start tag of the first element `<tag ` in `content`.
fn tag_of(content: &str, tag: &str) -> String {
    let at = content.find(&format!("<{tag} ")).unwrap_or_else(|| panic!("no {tag} in {content}"));
    content[at..at + content[at..].find('>').expect("a tag's end")].to_owned()
}

fn attr(tag: &str, name: &str) -> Option<String> {
    let at = tag.find(&format!(" {name}=\""))? + name.len() + 3;
    Some(tag[at..at + tag[at..].find('"')?].to_owned())
}

fn number_of(text: &str) -> f64 {
    text.trim_end_matches(|c: char| c.is_ascii_alphabetic() || c == '%').parse().unwrap_or_else(|_| panic!("a length: {text}"))
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ V11

/// The first hand-written file: a level connector C1 from (2, 5) to (10, 5) cm and C2 from (4, 10) cm whose `draw:end-shape` names C1, its end written at (6, 5) cm.
fn libreoffice_glue(end: (f64, f64)) -> Drawing {
    Drawing::new().page(&format!(
        "{}{}",
        connector("C1", "c1", "", (2.0, 5.0, 10.0, 5.0)),
        connector("C2", "c2", r#"draw:end-shape="c1""#, (4.0, 10.0, end.0, end.1)),
    ))
}

#[test]
fn v11_an_end_that_libreoffice_glued_to_a_connector_reads_as_point_glue_to_a_row_added_there() {
    let dir = Dir::new();
    let s = open_drawing(&dir, &libreoffice_glue((6.0, 5.0)));
    let d = s.document().unwrap();
    let (c1, c2) = (id_of(d, 0, "C1"), id_of(d, 0, "C2"));
    let glued = glue_by_name(d);
    assert!(glued.contains(&("C2".to_owned(), "end", "C1".to_owned(), 100)), "point glue to the first row added: {glued:?}");
    assert!(!glued.iter().any(|g| g.3 == 3), "no whole-shape glue on a connector: {glued:?}");
    // A connector read from a file has the four standard points of its frame, and the middle of its line is two of them (top and bottom, rows 0 and 2): the end the file draws
    // there takes the first, as an end let go at a connection point does, and no row is added.
    let points = points_of(d, c1);
    assert_eq!(points.len(), 4, "the four standard points, none added: {points:?}");
    assert!(near_point(points[0].1, end_at(d, c2, "End")), "row 0 is where the file draws the end: {points:?} {:?}", end_at(d, c2, "End"));
    assert!(cell_formula(d, c2, "EndX").is_some_and(|f| f.contains("Connections")), "the end holds the point-glue formula");
}

#[test]
fn v11_an_end_written_off_the_connector_is_taken_where_the_file_draws_it() {
    let dir = Dir::new();
    let s = open_drawing(&dir, &libreoffice_glue((7.0, 8.0)));
    let d = s.document().unwrap();
    let (c1, c2) = (id_of(d, 0, "C1"), id_of(d, 0, "C2"));
    let glued = glue_by_name(d);
    assert!(glued.contains(&("C2".to_owned(), "end", "C1".to_owned(), 104)), "point glue to the row added after the four standard ones: {glued:?}");
    assert!(!glued.iter().any(|g| g.3 == 3), "no whole-shape glue on a connector: {glued:?}");
    let points = points_of(d, c1);
    assert_eq!(points.len(), 5, "{points:?}");
    assert!(near_point(points[4].1, end_at(d, c2, "End")), "the file's place is taken as it is: {points:?}");
    assert!(row_is_plain(d, c1, 4), "plain values in the connector's frame");
    // The file as read holds no change of its own: a save of it is no edit.
    let mut s = s;
    let saved = run(&mut s, "file.save", json!({}));
    assert_eq!(saved["edited"], false, "{saved}");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ V10

/// The drawing as a session: rectangles A, B and D, C1 from A to B (level), and C2 from D to a free place, its end then glued to C1 at (3, 6).
fn world() -> (Session, u32, u32) {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "legacy.rectangle", 2.0, 6.0);
    let b = drop_shape(&mut s, "legacy.rectangle", 6.0, 6.0);
    let d = drop_shape(&mut s, "legacy.rectangle", 3.0, 3.0);
    let c1 = made_id(&run(&mut s, "connector.add", json!({"from": {"id": a, "point": 3}, "to": {"id": b, "point": 1}})));
    let c2 = made_id(&run(&mut s, "connector.add", json!({"from": {"id": d}, "to": {"x": 3.0, "y": 5.0}})));
    run(&mut s, "connector.reconnect", json!({"id": c2, "end": "end", "target": {"id": c1, "x": 3.0, "y": 6.02}}));
    (s, c1, c2)
}

fn page_height(d: &Document) -> f64 {
    let at = SheetRef::Page(d.pages.get(0).unwrap().id);
    Resolver::new(d)
        .resolve(&at, &CellAddr::direct("PageHeight"))
        .and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()))
        .unwrap()
}

/// The start tag of the connector called `name` in `content`.
fn connector_tag(content: &str, name: &str) -> String {
    content
        .match_indices("<draw:connector ")
        .map(|(at, _)| content[at..at + content[at..].find('>').expect("a tag's end")].to_owned())
        .find(|t| t.contains(&format!("draw:name=\"{name}\"")))
        .unwrap_or_else(|| panic!("no connector {name}"))
}

#[test]
fn v10_an_end_glued_to_a_connector_is_written_free_where_it_is_drawn_and_the_glue_rides_in_the_data() {
    let (mut s, c1, c2) = world();
    let dir = Dir::new();
    let path = dir.path("glue.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let bytes = dir.read("glue.odg");
    let content = content_of(&bytes);
    let tag = connector_tag(&content, &format!("Connector.{c2}"));
    assert_eq!(attr(&tag, "draw:end-shape"), None, "no end-shape: LibreOffice would move the end to the connector's own place: {tag}");
    assert_eq!(attr(&tag, "draw:end-glue-point"), None, "{tag}");
    assert!(attr(&tag, "draw:start-shape").is_some(), "the begin is glued to its box as before: {tag}");
    let d = s.document().unwrap();
    let height = page_height(d);
    let (x2, y2) = (number_of(&attr(&tag, "svg:x2").unwrap()), number_of(&attr(&tag, "svg:y2").unwrap()));
    let unit = attr(&tag, "svg:x2").unwrap();
    let per_inch = if unit.ends_with("cm") {
        2.54
    } else if unit.ends_with("mm") {
        25.4
    } else {
        1.0
    };
    assert!(near(x2 / per_inch, 3.0) && near(y2 / per_inch, height - 6.0), "the end is written where it is drawn: {tag}");
    // Opened again, the end is glued to the row again.
    let back = open_bytes_in(&dir, "again.odg", &bytes);
    let d = back.document().unwrap();
    let (c1b, c2b) = (id_of(d, 0, &format!("Connector.{c1}")), id_of(d, 0, &format!("Connector.{c2}")));
    let glued = glue_by_name(d);
    assert!(glued.contains(&(format!("Connector.{c2}"), "end", format!("Connector.{c1}"), 100)), "glued again: {glued:?}");
    assert!(near_point(end_at(d, c2b, "End"), (3.0, 6.0)), "{:?}", end_at(d, c2b, "End"));
    assert_eq!(points_of(d, c1b).len(), 1, "C1's added row came back");
    // Another program moved the end: the markup stands, and the end is free at its place.
    let written = attr(&tag, "svg:x2").unwrap();
    let suffix: String = written.chars().skip_while(|c| c.is_ascii_digit() || matches!(c, '.' | '-')).collect();
    let moved = content.replacen(&format!("svg:x2=\"{written}\""), &format!("svg:x2=\"{}{suffix}\"", number_of(&written) + per_inch), 1);
    assert_ne!(moved, content, "the end was moved by hand");
    let edited = crate::conn_points_files::with_content(&bytes, &moved);
    let again = open_bytes_in(&dir, "moved.odg", &edited);
    let d = again.document().unwrap();
    let c2m = id_of(d, 0, &format!("Connector.{c2}"));
    let glued = glue_by_name(d);
    assert!(!glued.iter().any(|g| g.0 == format!("Connector.{c2}") && g.1 == "end"), "the end is free: {glued:?}");
    assert!(near_point(end_at(d, c2m, "End"), (4.0, 6.0)), "free at the markup's place: {:?}", end_at(d, c2m, "End"));
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ V9

#[test]
fn v9_a_line_drawn_in_diacraft_holds_the_row_in_its_glue_points_and_the_end_names_it() {
    let mut s = blank_session();
    let d = drop_shape(&mut s, "legacy.rectangle", 3.0, 3.0);
    let l = made_id(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[2.0, 6.0], [6.0, 6.0]]})));
    let c = made_id(&run(&mut s, "connector.add", json!({"from": {"id": d}, "to": {"x": 3.0, "y": 5.0}})));
    run(&mut s, "connector.reconnect", json!({"id": c, "end": "end", "target": {"id": l, "x": 3.0, "y": 6.0}}));
    let dir = Dir::new();
    let path = dir.path("line.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let bytes = dir.read("line.odg");
    let content = content_of(&bytes);
    let tag = connector_tag(&content, &format!("Connector.{c}"));
    // A line DiaCraft draws is a custom shape, whose glue points LibreOffice keeps: the end names it and a point past the four standard ones.
    assert!(attr(&tag, "draw:end-shape").is_some(), "{tag}");
    let point: u32 = attr(&tag, "draw:end-glue-point").expect("a glue point").parse().unwrap();
    assert!(point >= 4, "{tag}");
    assert!(content.contains("draw:glue-points="), "the custom shape lists the added point: {content}");
    let back = open_bytes_in(&dir, "again.odg", &bytes);
    let doc = back.document().unwrap();
    let c_again = doc.pages.get(0).unwrap().shapes.iter().find(|s| s.name_u.as_deref() == Some(&format!("Connector.{c}"))).unwrap().id;
    assert!(glue_by_name(doc).iter().any(|g| g.1 == "end" && g.3 >= 100), "glued again: {:?}", glue_by_name(doc));
    assert!(near_point(end_at(doc, c_again, "End"), (3.0, 6.0)), "{:?}", end_at(doc, c_again, "End"));
}

#[test]
fn v9_a_draw_line_of_a_file_gets_the_added_row_as_a_glue_point_in_libreoffices_form() {
    let drawing = Drawing::new().page(&format!(
        "{}{}{}",
        line("L", "l", (2.0, 5.0, 10.0, 5.0)),
        rectangle("D", "d", (14.0, 10.0, 3.0, 2.0)),
        connector("C", "c", r#"draw:start-shape="d" draw:start-glue-point="0""#, (15.5, 10.0, 15.5, 8.0)),
    ));
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing);
    let (l, c) = (id_of(s.document().unwrap(), 0, "L"), id_of(s.document().unwrap(), 0, "C"));
    // The place at 4 cm of the line, which runs from 2 to 10 cm: a share of -0.25 of its width from its middle.
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    let frame = diacraft_engine::draw::shape_frame(s.document().unwrap(), page, l).unwrap();
    let at = (frame.pin_x - frame.width / 2.0 + 2.0 / 2.54, frame.pin_y);
    run(&mut s, "connector.reconnect", json!({"id": c, "end": "end", "target": {"id": l, "x": at.0, "y": at.1}}));
    let saved = run(&mut s, "file.save", json!({}));
    assert_eq!(saved["edited"], true, "{saved}");
    let content = content_of(&dir.read("a.odg"));
    let line_at = content.find("<draw:line ").expect("the line");
    let line_end = line_at + content[line_at..].find("</draw:line>").expect("its end");
    let inside = &content[line_at..line_end];
    let glue = tag_of(inside, "draw:glue-point");
    let (x, y) = (number_of(&attr(&glue, "svg:x").expect("an x")), number_of(&attr(&glue, "svg:y").expect("a y")));
    assert_eq!(attr(&glue, "draw:id").as_deref(), Some("4"), "{glue}");
    assert!(near(x, -2.5) && near(y, 0.0), "a share of -0.25 of the frame from its middle is -2.5 cm: {glue}");
    let tag = connector_tag(&content, "C");
    assert_eq!(attr(&tag, "draw:end-shape").as_deref(), Some("l"), "{tag}");
    assert_eq!(attr(&tag, "draw:end-glue-point").as_deref(), Some("4"), "{tag}");
    let back = open_bytes_in(&dir, "again.odg", &dir.read("a.odg"));
    let doc = back.document().unwrap();
    let c_again = id_of(doc, 0, "C");
    assert!(glue_by_name(doc).contains(&("C".to_owned(), "end", "L".to_owned(), 104)), "{:?}", glue_by_name(doc));
    assert!(near_point(end_at(doc, c_again, "End"), at), "{:?} want {at:?}", end_at(doc, c_again, "End"));
}
