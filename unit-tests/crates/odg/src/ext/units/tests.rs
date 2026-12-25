use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Row, Section, Sheet};

use super::lengths::list;
use super::*;

fn unit(text: &str) -> Unit {
    Some(Arc::from(text))
}

fn cell(u: Option<&str>) -> Cell {
    let cell = Cell::number(1.0);
    match u {
        Some(u) => cell.with_unit(u),
        None => cell,
    }
}

fn sheet_of(cells: &[(&str, Option<&str>)]) -> Sheet {
    let mut sheet = Sheet::default();
    for (name, u) in cells {
        sheet.cells.insert(CellName::new(name), cell(*u));
    }
    sheet
}

/// A `Geometry` section of `LineTo` rows.
fn geometry(rows: &[&[(&str, Option<&str>)]]) -> Arc<Section> {
    let mut section = Section::new("Geometry", Some(0));
    for cells in rows {
        let mut row = Row { row_type: Some(Arc::from("LineTo")), ..Row::default() };
        for (name, u) in *cells {
            row.cells.insert(CellName::new(name), cell(*u));
        }
        section.rows.push(Arc::new(row));
    }
    Arc::new(section)
}

fn own_unit<'a>(sheet: &'a Sheet, name: &str) -> Option<&'a str> {
    sheet.cells.get(name)?.unit.as_deref()
}

fn row_unit<'a>(sheet: &'a Sheet, row: usize, name: &str) -> Option<&'a str> {
    sheet.sections.first()?.rows.get(row)?.cells.get(name)?.unit.as_deref()
}

/// What a list names for a shape whose markup gives every length in millimetres.
fn beside_millimetres(sheet: &Sheet) -> String {
    list(sheet, Of::Shape, |_| Some(unit("MM")), |_, _, _| Some(unit("MM"))).text()
}

#[test]
fn a_list_is_written_as_its_tokens_and_reads_back() {
    let row = |row: Option<u32>, cell: &str| Place::Row { section: "Paragraph".to_owned(), ix: Some(0), row, cell: cell.to_owned() };
    let said = Units {
        alone: Some(unit("IN")),
        cells: vec![(Place::Cell("Height".to_owned()), unit("FT")), (row(Some(2), "IndLeft"), None), (row(None, "IndRight"), unit("PT"))],
    };
    assert_eq!(said.text(), "IN Height=FT Paragraph.0.2.IndLeft=- Paragraph.0.*.IndRight=PT");
    assert_eq!(Units::parse(&said.text()), (said, 0));
}

#[test]
fn a_token_of_a_unit_alone_reads_only_as_the_first_and_a_token_that_does_not_read_is_counted() {
    let (said, unread) = Units::parse("IN Foo=MM Geometry.0.99.X=MM A=B=C MM Geometry.0.0.X=MM");
    assert_eq!(said.alone, Some(unit("IN")));
    assert_eq!(said.text(), "IN Foo=MM Geometry.0.99.X=MM");
    assert_eq!(unread, 3);
}

#[test]
fn a_unit_word_longer_than_any_unit_is_left_out_and_counted() {
    let (long, most) = ("A".repeat(33), "A".repeat(32));
    let (units, unread) = Units::parse(&format!("PinX={long} PinY={most}"));
    assert_eq!((units.cells.len(), unread), (1, 1));
}

#[test]
fn a_later_token_goes_over_an_earlier_one_and_over_the_unit_alone() {
    let mut sheet = sheet_of(&[("Width", Some("MM")), ("Height", Some("MM")), ("LineWeight", Some("PT"))]);
    sheet.sections.push(geometry(&[&[("X", Some("MM")), ("Y", Some("MM"))], &[("X", Some("MM")), ("Y", Some("MM"))]]));
    let (said, _) = Units::parse("IN Width=MM Width=FT Geometry.0.*.X=MM Geometry.0.2.X=CM Foo=MM Geometry.0.99.X=MM");
    said.apply(&mut sheet, Of::Shape);
    assert_eq!([own_unit(&sheet, "Width"), own_unit(&sheet, "Height")], [Some("FT"), Some("IN")]);
    // The unit alone is the unit of the frame and outline cells and of no other.
    assert_eq!(own_unit(&sheet, "LineWeight"), Some("PT"));
    assert_eq!([row_unit(&sheet, 0, "X"), row_unit(&sheet, 1, "X")], [Some("MM"), Some("CM")]);
    assert_eq!([row_unit(&sheet, 0, "Y"), row_unit(&sheet, 1, "Y")], [Some("IN"), Some("IN")]);
}

#[test]
fn a_change_to_a_cell_takes_the_place_of_its_token_and_the_unit_alone_needs_none() {
    let (mut said, _) = Units::parse("IN Height=FT");
    let name = |name: &str| Place::Cell(name.to_owned());
    said.set(&[(name("Width"), unit("IN")), (name("Height"), unit("MM")), (name("LineWeight"), unit("PT"))], Of::Shape);
    assert_eq!(said.text(), "IN Height=MM LineWeight=PT");
}

#[test]
fn the_unit_most_differing_frame_cells_have_stands_alone_where_no_other_cell_disputes_it() {
    let frame = |width: &'static str, height: &'static str, rest: Option<&'static str>| {
        let mut cells = vec![("Width", Some(width)), ("Height", Some(height))];
        cells.extend(["PinX", "PinY", "LocPinX", "LocPinY"].map(|name| (name, rest)));
        sheet_of(&cells)
    };
    assert_eq!(beside_millimetres(&frame("IN", "FT", Some("IN"))), "IN Height=FT");
    assert_eq!(beside_millimetres(&frame("IN", "IN", Some("MM"))), "Height=IN Width=IN");
    assert_eq!(beside_millimetres(&frame("MM", "MM", Some("MM"))), "");
    assert_eq!(beside_millimetres(&frame("mm", "Mm", Some("MM"))), "");
    let mut none = sheet_of(&[]);
    for name in ["Width", "Height", "PinX", "PinY"] {
        none.cells.insert(CellName::new(name), cell(None));
    }
    assert_eq!(beside_millimetres(&none), "-");
}

#[test]
fn a_cell_of_every_row_in_one_unit_is_named_once() {
    let mut sheet = sheet_of(&[("Width", Some("MM"))]);
    sheet.sections.push(geometry(&[&[("X", Some("IN"))], &[("X", Some("IN"))]]));
    assert_eq!(beside_millimetres(&sheet), "Geometry.0.*.X=IN");
    // With nothing else to dispute it the unit of the outline stands alone.
    sheet.cells.insert(CellName::new("Width"), cell(Some("IN")));
    assert_eq!(beside_millimetres(&sheet), "IN");
}

#[test]
fn a_page_has_a_unit_alone_and_a_style_sheet_names_each_cell() {
    let page = sheet_of(&[("PageWidth", Some("MM")), ("PageHeight", Some("MM")), ("DrawingScale", Some("MM"))]);
    assert_eq!(list(&page, Of::Page, |_| Some(unit("IN")), |_, _, _| None).text(), "MM");
    let style = sheet_of(&[("LineWeight", None), ("LeftMargin", Some("PT"))]);
    assert_eq!(list(&style, Of::Style, |_| Some(unit("CM")), |_, _, _| None).text(), "LeftMargin=PT LineWeight=-");
}
