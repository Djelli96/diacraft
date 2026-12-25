//! The unit of a length (and vectors): where the markup gives a length
//! cell another unit than the model's, DiaCraft's data names the model's as `units`, and the reader puts it back.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Cells, Document, Shape, Sheet, Style, Value};
use diacraft_odg::{Limits, ReadReport, WriteOptions, read, write_with};

use crate::ext::carry::repack;
use crate::package::flat::Flat;
use crate::support::drawing::{Drawing, close};
use crate::write::model::document::model_write::blank;
use crate::write::plan::write_core::{custom, has_part, open, open_bytes, part, real, shape_mut};
use crate::write::shapes::write_groups::group;
use crate::write::shapes::write_new::{push_shape, rectangle};

const DOCUMENT: &str = "DiaCraft/document.xml";

const FRAME: [&str; 6] = ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY"];

/// The page's length cells, each with its millimetres.
const PAGE_CELLS: [(&str, f64); 8] = [
    ("PageWidth", 210.0),
    ("PageHeight", 297.0),
    ("PageScale", 1.0),
    ("DrawingScale", 1.0),
    ("PageLeftMargin", 10.0),
    ("PageRightMargin", 10.0),
    ("PageTopMargin", 10.0),
    ("PageBottomMargin", 10.0),
];

/// The unit most cells of a rectangle have, the units of the others, and what `units` is to say.
type Case = (Option<&'static str>, &'static [(&'static str, &'static str)], Option<&'static str>);

/// `shape` with each length it shows in inches shown in centimetres, the unit of the page of [`Drawing::a4`], for the tests of other things: a length
/// in the page's unit needs no `units`. Each value, which is in inches whatever the unit says, is as it was.
pub fn in_centimetres(mut shape: Shape) -> Shape {
    fn put(cells: &mut Cells) {
        for cell in cells.values_mut().filter(|cell| cell.unit.as_deref() == Some("IN")) {
            cell.unit = Some(Arc::from("CM"));
        }
    }
    let sheet = Arc::make_mut(&mut shape.sheet);
    put(&mut sheet.cells);
    for section in &mut sheet.sections {
        for row in Arc::make_mut(section).rows.iter_mut() {
            put(&mut Arc::make_mut(row).cells);
        }
    }
    shape
}

/// A drawing of one empty page of 210 by 297 mm whose lengths have the unit `unit`, under a root style that holds no length.
fn page_in(unit: &str) -> Document {
    let mut doc = blank(0);
    let sheet = Arc::make_mut(&mut Arc::make_mut(doc.pages.get_mut(0).unwrap()).sheet);
    for (name, millimetres) in PAGE_CELLS {
        sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_number(millimetres / 25.4).unwrap()).with_unit(unit));
    }
    let root = Arc::make_mut(doc.styles.get_mut(0).unwrap());
    let sheet = Arc::make_mut(&mut root.sheet);
    sheet
        .cells
        .retain(|name, _| !matches!(name.as_str(), "LineWeight" | "LeftMargin" | "RightMargin" | "TopMargin" | "BottomMargin" | "DefaultTabStop"));
    sheet.sections.clear();
    doc
}

/// The rectangle: 2 in by 1 in with its pin at (2 in, 3 in), its outline and connection points in inches, and a line of 1 pt.
fn inch_rectangle(id: u32) -> Shape {
    let mut shape = rectangle(id, &format!("Rectangle.{id}"), (0.0, 0.0, 5.08, 2.54));
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.cells.insert(CellName::new("PinX"), Cell::number(2.0).with_unit("IN"));
    sheet.cells.insert(CellName::new("PinY"), Cell::number(3.0).with_unit("IN"));
    sheet.cells.insert(CellName::new("LineWeight"), Cell::constant(Value::from_number(1.0 / 72.0).unwrap()).with_unit("PT"));
    shape
}

/// `shape` with `rest` as the unit of its frame cells and of the `X` and `Y` of its rows, but the unit `own` gives the frame cells it names.
fn with_units(mut shape: Shape, rest: Option<&str>, own: &[(&str, &str)]) -> Shape {
    let sheet = Arc::make_mut(&mut shape.sheet);
    for name in FRAME {
        if let Some(cell) = sheet.cells.get_mut(name) {
            cell.unit = own.iter().find(|(named, _)| *named == name).map(|(_, unit)| *unit).or(rest).map(Arc::from);
        }
    }
    for section in &mut sheet.sections {
        for row in Arc::make_mut(section).rows.iter_mut() {
            let cells = &mut Arc::make_mut(row).cells;
            for name in ["X", "Y"] {
                if let Some(cell) = cells.get_mut(name) {
                    cell.unit = rest.map(Arc::from);
                }
            }
        }
    }
    shape
}

/// The unit of each frame cell of `shape` and of each `X` and `Y` of its outline and its connection points, by name.
fn units_held(shape: &Shape) -> Vec<(String, Option<String>)> {
    let unit = |cell: &Cell| cell.unit.as_deref().map(str::to_owned);
    let mut out: Vec<(String, Option<String>)> = FRAME.iter().filter_map(|name| Some(((*name).to_owned(), unit(shape.sheet.cell(name)?)))).collect();
    for section in shape.sheet.sections.iter().filter(|s| matches!(s.name.as_str(), "Geometry" | "Connection")) {
        // The cells of a relative row are shares of the frame, which have no unit.
        for (at, row) in section.rows.iter().enumerate().filter(|(_, row)| row.row_type.as_deref().is_none_or(|kind| !kind.starts_with("Rel"))) {
            for name in ["X", "Y"] {
                if let Some(cell) = row.cells.get(name) {
                    out.push((format!("{}.{at}.{name}", section.name.as_str()), unit(cell)));
                }
            }
        }
    }
    out
}

fn every_unit_is(shape: &Shape, unit: &str) {
    let held = units_held(shape);
    assert!(held.len() > FRAME.len(), "the outline is there: {held:?}");
    assert!(held.iter().all(|(_, found)| found.as_deref() == Some(unit)), "{unit}: {held:?}");
}

fn written(doc: &Document) -> Vec<u8> {
    write_with(doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("the writer refused: {e}")).bytes
}

fn read_back(bytes: &[u8]) -> (Document, ReadReport) {
    read(bytes, &Limits::default()).unwrap_or_else(|e| panic!("not read: {e}"))
}

fn top(doc: &Document, at: usize) -> Shape {
    doc.pages.get(0).unwrap().shapes.get(at).unwrap().as_ref().clone()
}

fn number(shape: &Shape, name: &str) -> f64 {
    shape.sheet.cell(name).and_then(|c| c.value.as_ref()?.number()).unwrap_or_else(|| panic!("no number in {name}"))
}

fn unit_of<'a>(sheet: &'a Sheet, name: &str) -> Option<&'a str> {
    sheet.cell(name).unwrap_or_else(|| panic!("no cell {name}")).unit.as_deref()
}

/// The drawing of V164: its rectangle, in the units `rest` and `own` give it, on a page in millimetres.
fn one_rectangle(rest: Option<&str>, own: &[(&str, &str)]) -> Document {
    let mut doc = page_in("MM");
    push_shape(&mut doc, with_units(inch_rectangle(1), rest, own));
    doc
}

#[test]
fn a_rectangle_in_inches_on_a_page_in_millimetres_is_written_in_millimetres_and_reads_back_in_inches() {
    let doc = one_rectangle(Some("IN"), &[]);
    let bytes = written(&doc);
    let content = part(&bytes, "content.xml");
    for said in [r#"svg:width="50.8mm""#, r#"svg:height="25.4mm""#, r#"svg:stroke-width="1pt""#, r#"diacraft:version="1""#, r#"diacraft:units="IN""#]
    {
        assert!(content.contains(said), "{said}: {content}");
    }
    assert!(!content.contains("diacraft:id=") && !content.contains("diacraft:cells="), "`units` alone is added: {content}");
    let (back, report) = read_back(&bytes);
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    let (model, shape) = (top(&doc, 0), top(&back, 0));
    assert_eq!(units_held(&shape), units_held(&model));
    for name in FRAME {
        close(number(&shape, name), number(&model, name));
    }
    assert_eq!(unit_of(&shape.sheet, "LineWeight"), Some("PT"));
}

#[test]
fn the_unit_most_cells_share_is_said_once_and_each_other_unit_by_its_cell() {
    let cases: [Case; 4] = [
        (Some("IN"), &[("Height", "FT")], Some("IN Height=FT")),
        (Some("MM"), &[("Width", "IN"), ("Height", "IN")], Some("Height=IN Width=IN")),
        (Some("MM"), &[], None),
        (None, &[], Some("-")),
    ];
    for (rest, own, expected) in cases {
        let doc = one_rectangle(rest, own);
        let bytes = written(&doc);
        let content = part(&bytes, "content.xml");
        let said = content.split_once("diacraft:units=\"").map(|(_, tail)| tail.split('"').next().unwrap());
        assert_eq!(said, expected, "{rest:?} {own:?}: {content}");
        assert_eq!(units_held(&top(&read_back(&bytes).0, 0)), units_held(&top(&doc, 0)), "{rest:?} {own:?}");
    }
}

#[test]
fn a_drawing_whose_lengths_have_the_pages_unit_is_written_with_no_units() {
    let mut doc = page_in("IN");
    let mut shape = inch_rectangle(1);
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("LineWeight"), Cell::number(0.01).with_unit("IN"));
    push_shape(&mut doc, shape);
    let bytes = written(&doc);
    assert!(!part(&bytes, "content.xml").contains("units=\""), "{}", part(&bytes, "content.xml"));
    assert!(!has_part(&bytes, DOCUMENT) || !part(&bytes, DOCUMENT).contains("units=\""), "{}", part(&bytes, DOCUMENT));
}

/// `content` with the attribute `name` of its first custom shape given as `value`.
fn with_length(content: &str, name: &str, value: &str) -> String {
    let element = content.find("<draw:custom-shape ").unwrap();
    let start = element + content[element..].find(&format!(" {name}=\"")).unwrap() + name.len() + 3;
    let end = start + content[start..].find('"').unwrap();
    format!("{}{value}{}", &content[..start], &content[end..])
}

#[test]
fn a_length_another_program_changed_takes_the_new_value_and_keeps_its_unit() {
    let bytes = written(&one_rectangle(Some("IN"), &[]));
    let moved = repack(&bytes, "content.xml", |content| {
        [("svg:x", "2cm"), ("svg:y", "5cm"), ("svg:width", "7.62cm"), ("svg:height", "2.54cm")]
            .into_iter()
            .fold(content, |content, (name, value)| with_length(&content, name, value))
    });
    let shape = top(&read_back(&moved).0, 0);
    close(number(&shape, "Width"), 3.0);
    close(number(&shape, "Height"), 1.0);
    every_unit_is(&shape, "IN");
    // A file with no `units`, as another program or an earlier release leaves it, has the markup's.
    let plain = repack(&moved, "content.xml", |content| content.replacen(" diacraft:units=\"IN\"", "", 1));
    let shape = top(&read_back(&plain).0, 0);
    close(number(&shape, "Width"), 3.0);
    every_unit_is(&shape, "CM");
}

/// A group named `Box` in inches holding two of the rectangles side by side.
fn inch_group(first: u32) -> Shape {
    let members = [1.0, 3.0]
        .into_iter()
        .zip(first..)
        .map(|(pin, id)| {
            let mut shape = inch_rectangle(id);
            let sheet = Arc::make_mut(&mut shape.sheet);
            sheet.cells.insert(CellName::new("PinX"), Cell::number(pin).with_unit("IN"));
            sheet.cells.insert(CellName::new("PinY"), Cell::number(0.5).with_unit("IN"));
            shape
        })
        .collect();
    let mut shape = with_units(group(first + 2, (2.54, 2.54, 12.7, 5.08), members), Some("IN"), &[]);
    shape.name = Some(Arc::from("Box"));
    shape.name_u = Some(Arc::from("Box"));
    shape
}

/// The first `tag` element of the document file, with what it holds.
fn entry<'a>(file: &'a str, tag: &str) -> &'a str {
    let rest = &file[file.find(&format!("<diacraft:{tag} ")).unwrap_or_else(|| panic!("no {tag}: {file}"))..];
    let open = rest.find('>').unwrap();
    if rest[..open].ends_with('/') {
        return &rest[..=open];
    }
    let close = format!("</diacraft:{tag}>");
    &rest[..rest.find(&close).unwrap() + close.len()]
}

#[test]
fn a_page_and_a_group_keep_their_units_on_their_entries() {
    let mut doc = page_in("MM");
    push_shape(&mut doc, inch_group(1));
    let bytes = written(&doc);
    let file = part(&bytes, DOCUMENT);
    let page = entry(&file, "page");
    assert!(page.contains(r#"units="MM""#) && !page.contains("PageWidth"), "{page}");
    assert!(entry(&file, "group").contains(r#"units="IN""#), "{file}");
    let (back, report) = read_back(&bytes);
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    let sheet = &back.pages.get(0).unwrap().sheet;
    assert!(PAGE_CELLS.iter().all(|(name, _)| sheet.cell(name).is_none_or(|c| c.unit.as_deref() == Some("MM"))), "{sheet:?}");
    let shape = top(&back, 0);
    assert_eq!(unit_of(&shape.sheet, "Width"), Some("IN"));
    every_unit_is(shape.children.get(1).unwrap(), "IN");
}

#[test]
fn a_page_names_the_one_cell_in_another_unit_and_a_style_sheet_names_each() {
    let mut doc = page_in("IN");
    let page = Arc::make_mut(&mut Arc::make_mut(doc.pages.get_mut(0).unwrap()).sheet);
    page.cells.insert(CellName::new("DrawingScale"), Cell::constant(Value::from_number(1.0 / 25.4).unwrap()).with_unit("FT"));
    let mut wire = Sheet::default();
    wire.cells.insert(CellName::new("LineWeight"), Cell::number(0.01));
    let name = || Some(Arc::from("Wire"));
    doc.styles.push(Arc::new(Style { id: 1, name: name(), name_u: name(), sheet: Arc::new(wire), ..Style::default() }));
    let bytes = written(&doc);
    let file = part(&bytes, DOCUMENT);
    assert!(entry(&file, "page").contains(r#"units="DrawingScale=FT""#), "{file}");
    assert!(file.contains(r#"<diacraft:Cell N="LineWeight" V="0.01"/>"#), "the new style sheet's cell rides with no unit: {file}");
    let back = read_back(&bytes).0;
    let sheet = &back.pages.get(0).unwrap().sheet;
    assert_eq!([unit_of(sheet, "DrawingScale"), unit_of(sheet, "PageWidth")], [Some("FT"), Some("IN")]);
    let wire = back.styles.iter().find(|s| s.name_u.as_deref() == Some("Wire")).expect("the style sheet");
    assert_eq!(unit_of(&wire.sheet, "LineWeight"), None);
}

#[test]
fn a_style_sheet_of_the_file_whose_unit_alone_changed_names_it_in_its_entry() {
    let wire = r#"<style:style style:name="Wire" style:family="graphic"><style:graphic-properties svg:stroke-width="0.254mm"/></style:style>"#;
    let mut o = open(&Drawing::a4().common(wire).page(&custom("s1", "1cm")));
    let at = o.doc.styles.iter().position(|s| s.name_u.as_deref() == Some("Wire")).expect("the style sheet");
    let style = Arc::make_mut(o.doc.styles.get_mut(at).unwrap());
    Arc::make_mut(&mut style.sheet).cells.get_mut("LineWeight").expect("its line weight").unit = Some(Arc::from("PT"));
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    let file = part(&saved.bytes, DOCUMENT);
    assert!(file.contains(r#"units="LineWeight=PT""#), "{file}");
    let (back, report) = read_back(&saved.bytes);
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    let wire = back.styles.iter().find(|s| s.name_u.as_deref() == Some("Wire")).expect("the style sheet");
    assert_eq!(unit_of(&wire.sheet, "LineWeight"), Some("PT"));
}

#[test]
fn a_group_of_a_flat_drawing_keeps_its_unit_on_a_style_of_its_own() {
    let mut o = open_bytes(Flat::of(&Drawing::a4().page(&custom("s1", "1cm"))).bytes());
    let first = o.index.next_id(0).unwrap();
    push_shape(&mut o.doc, inch_group(first));
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    let text = String::from_utf8(saved.bytes.clone()).unwrap();
    assert!(text.contains(r#"diacraft:units="IN""#), "{text}");
    let back = open_bytes(saved.bytes);
    let shape = top(&back.doc, 1);
    assert_eq!(unit_of(&shape.sheet, "Width"), Some("IN"));
    every_unit_is(shape.children.get(0).unwrap(), "IN");
    assert_eq!(unit_of(&back.doc.pages.get(0).unwrap().sheet, "PageWidth"), Some("CM"));
}

#[test]
fn a_unit_changed_alone_is_saved_as_units_with_the_element_as_it_was() {
    let style = r#"<style:style style:name="gr1" style:family="graphic"><style:graphic-properties draw:stroke="solid"/></style:style>"#;
    let shape = r#"<draw:custom-shape draw:style-name="gr1" draw:name="A" svg:x="25.4mm" svg:y="25.4mm" svg:width="50.8mm" svg:height="25.4mm"><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="rectangle"/></draw:custom-shape>"#;
    let mut o = open(&Drawing::a4().auto(style).page(shape));
    let id = top(&o.doc, 0).id;
    let sheet = Arc::make_mut(&mut shape_mut(&mut o.doc, 0, id).sheet);
    sheet.cells.get_mut("Width").unwrap().unit = Some(Arc::from("IN"));
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    assert!(saved.edited, "a unit alone is an edit");
    let (before, after) = (part(&o.bytes, "content.xml"), part(&saved.bytes, "content.xml"));
    let element = |content: &str| content[content.find("<draw:custom-shape ").unwrap()..content.find("</draw:custom-shape>").unwrap()].to_owned();
    assert_eq!(element(&after), element(&before));
    assert!(after.contains(r#"diacraft:units="Width=IN""#), "{after}");
    let back = open_bytes(saved.bytes.clone());
    let shape = top(&back.doc, 0);
    assert_eq!([unit_of(&shape.sheet, "Width"), unit_of(&shape.sheet, "Height")], [Some("IN"), Some("MM")]);
    let again = real(&back.doc, &saved.bytes, &back.index).unwrap();
    assert!(!again.edited && again.bytes == saved.bytes, "a second save is no edit");
}

#[test]
fn a_token_that_names_nothing_is_passed_over_and_one_that_does_not_read_is_warned_of_once() {
    let style = r#"<style:style style:name="gr1" style:family="graphic"><style:graphic-properties diacraft:version="1" diacraft:units="IN Foo=MM Geometry.0.99.X=MM A=B=C"/></style:style>"#;
    let shape = r#"<draw:custom-shape draw:style-name="gr1" draw:name="A" svg:x="2cm" svg:y="3cm" svg:width="4cm" svg:height="2cm"><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="rectangle"/></draw:custom-shape>"#;
    let (doc, report) = Drawing::a4().auto(style).page(shape).read();
    every_unit_is(&top(&doc, 0), "IN");
    assert_eq!(report.warned("diacraft_tier2_unreadable"), 1, "{:?}", report.warnings);
}
