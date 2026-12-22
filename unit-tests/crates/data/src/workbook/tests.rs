use diacraft_opc::PackageWriter;

use super::*;

const RELS: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const DOC: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const TRANSITIONAL: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const STRICT: &str = "http://purl.oclc.org/ooxml/spreadsheetml/main";

/// A one-sheet workbook: the namespace its parts declare, the rows of the sheet and the inside of its styles part.
fn workbook(namespace: &str, rows: &str, styles: &str) -> Vec<u8> {
    let types = br#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/></Types>"#;
    let mut zip = PackageWriter::new(types).unwrap();
    let root = format!(r#"<Relationships xmlns="{RELS}"><Relationship Id="w" Type="{DOC}/officeDocument" Target="book.xml"/></Relationships>"#);
    let book = format!(r#"<workbook xmlns="{namespace}" xmlns:r="{DOC}"><sheets><sheet name="Data" sheetId="1" r:id="a"/></sheets></workbook>"#);
    let rels = format!(
        r#"<Relationships xmlns="{RELS}"><Relationship Id="a" Type="{DOC}/worksheet" Target="data.xml"/><Relationship Id="s" Type="{DOC}/styles" Target="styles.xml"/></Relationships>"#
    );
    let data = format!(r#"<worksheet xmlns="{namespace}"><sheetData>{rows}</sheetData></worksheet>"#);
    let style_sheet = format!(r#"<styleSheet xmlns="{namespace}">{styles}</styleSheet>"#);
    for (part, xml) in
        [("/_rels/.rels", root), ("/book.xml", book), ("/_rels/book.xml.rels", rels), ("/data.xml", data), ("/styles.xml", style_sheet)]
    {
        zip.add_with(part, xml.as_bytes(), Some(false)).unwrap();
    }
    zip.finish().unwrap()
}

/// The first row of the one sheet a [`workbook`] of `namespace` holds.
fn first_row(namespace: &str, rows: &str, styles: &str) -> Vec<Cell> {
    let (book, _) = Workbook::open(&workbook(namespace, rows, styles)).unwrap();
    let (mut rows, _) = book.rows(0).unwrap();
    rows.remove(0)
}

#[test]
fn the_first_days_of_1900_are_the_transitional_ones() {
    let styles = r#"<cellXfs><xf numFmtId="0"/><xf numFmtId="14"/></cellXfs>"#;
    let rows = r#"<row><c s="1"><v>1</v></c><c s="1"><v>1.5</v></c><c s="1"><v>59</v></c><c s="1"><v>60</v></c><c s="1"><v>61</v></c><c s="1"><v>46085</v></c><c s="1"><v>0.5</v></c><c s="1"><v>-4.25</v></c></row>"#;
    assert_eq!(
        first_row(TRANSITIONAL, rows, styles),
        [
            Cell::Date("1900-01-01T00:00:00".into()),
            Cell::Date("1900-01-01T12:00:00".into()),
            Cell::Date("1900-02-28T00:00:00".into()),
            Cell::Date("1900-02-28T00:00:00".into()),
            Cell::Date("1900-03-01T00:00:00".into()),
            Cell::Date("2026-03-04T00:00:00".into()),
            Cell::Number(0.5),
            Cell::Number(-4.25),
        ]
    );
}

#[test]
fn a_strict_workbook_keeps_the_base_and_the_range_from_the_year_one() {
    let styles = r#"<cellXfs><xf numFmtId="14"/></cellXfs>"#;
    let rows = r#"<row><c s="0"><v>1.5</v></c><c s="0"><v>59</v></c><c s="0"><v>61</v></c><c s="0"><v>-4.25</v></c></row>"#;
    assert_eq!(
        first_row(STRICT, rows, styles),
        [
            Cell::Date("1899-12-31T12:00:00".into()),
            Cell::Date("1900-02-27T00:00:00".into()),
            Cell::Date("1900-03-01T00:00:00".into()),
            Cell::Date("1899-12-25T18:00:00".into()),
        ]
    );
}

#[test]
fn the_built_in_formats_of_east_asian_and_thai_workbooks_are_dates_from_serial_one() {
    // The styles 0 to 5 are the six built-in formats that are a date in one language and a time of day in another (34, 35, 52, 53, 55 and 56), 6 to 9 the always-date
    // formats 31, 27, 58 and 71, and 10 and 11 the never-date formats 32 and 61.
    let styles = r#"<cellXfs><xf numFmtId="34"/><xf numFmtId="35"/><xf numFmtId="52"/><xf numFmtId="53"/><xf numFmtId="55"/><xf numFmtId="56"/><xf numFmtId="31"/><xf numFmtId="27"/><xf numFmtId="58"/><xf numFmtId="71"/><xf numFmtId="32"/><xf numFmtId="61"/></cellXfs>"#;
    let dated: String = (0..10).map(|style| format!(r#"<c s="{style}"><v>46085</v></c>"#)).collect();
    let read = first_row(TRANSITIONAL, &format!("<row>{dated}</row>"), styles);
    assert_eq!(read.len(), 10);
    assert!(read.iter().all(|cell| matches!(cell, Cell::Date(date) if &**date == "2026-03-04T00:00:00")), "{read:?}");
    // A serial below 1 is a time of day, so the six formats that are a time in another language read it as the number, as 32 and 61 do at any serial.
    let numbers = r#"<row><c s="0"><v>0.5</v></c><c s="1"><v>0.5</v></c><c s="2"><v>0.5</v></c><c s="3"><v>0.5</v></c><c s="4"><v>0.5</v></c><c s="5"><v>0.5</v></c><c s="10"><v>0.5</v></c><c s="11"><v>46085</v></c></row>"#;
    assert_eq!(
        first_row(TRANSITIONAL, numbers, styles),
        [
            Cell::Number(0.5),
            Cell::Number(0.5),
            Cell::Number(0.5),
            Cell::Number(0.5),
            Cell::Number(0.5),
            Cell::Number(0.5),
            Cell::Number(0.5),
            Cell::Number(46085.),
        ]
    );
}

#[test]
fn the_three_answers_of_a_style_are_kept_in_a_strict_workbook() {
    // A strict workbook has no times of day below serial 1, so the always-date format keeps the date there and the one that is a time in another language does not.
    let styles = r#"<cellXfs><xf numFmtId="31"/><xf numFmtId="34"/></cellXfs>"#;
    assert_eq!(
        first_row(STRICT, r#"<row><c s="0"><v>0.5</v></c><c s="1"><v>0.5</v></c></row>"#, styles),
        [Cell::Date("1899-12-30T12:00:00".into()), Cell::Number(0.5)]
    );
}

#[test]
fn a_written_number_format_of_a_foreign_id_goes_by_its_code() {
    let styles = r#"<numFmts><numFmt numFmtId="27" formatCode="0.00"/></numFmts><cellXfs><xf numFmtId="27"/></cellXfs>"#;
    assert_eq!(first_row(TRANSITIONAL, r#"<row><c><v>46085</v></c></row>"#, styles), [Cell::Number(46085.)]);
}
