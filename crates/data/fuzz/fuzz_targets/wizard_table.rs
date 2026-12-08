#![no_main]

use diacraft_data::{Format, Source};
use diacraft_opc::PackageWriter;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((&mode, bytes)) = data.split_first() else { return };
    match mode % 5 {
        0 => inspect(Format::Csv, bytes),
        1 => inspect(Format::Tsv, bytes),
        2 => inspect(Format::Xlsx, bytes),
        _ if bytes.len() <= 64 * 1024 => {
            // Keep the archive and relationships valid to reach worksheet and defined-name parsing.
            if let Some(book) = fixture(bytes, mode % 5 == 3) {
                inspect(Format::Xlsx, &book);
            }
        }
        _ => {}
    }
});

fn inspect(format: Format, bytes: &[u8]) {
    if let Ok(source) = Source::open(format, bytes) {
        for (i, _) in source.choices().iter().take(2).enumerate() {
            if let Ok(table) = source.table(i, false) {
                assert!(table.rows.iter().all(|r| r.len() == table.headers.len()));
            }
        }
    }
}

fn fixture(payload: &[u8], mutate_rows: bool) -> Option<Vec<u8>> {
    let mut archive = PackageWriter::new(
        br#"<Types><Default Extension="rels" ContentType="application/xml"/><Default Extension="xml" ContentType="application/xml"/></Types>"#,
    )
    .ok()?;
    let rel = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
    let root = format!(r#"<Relationships><Relationship Id="b" Type="{rel}/officeDocument" Target="w.xml"/></Relationships>"#);
    let rels = format!(r#"<Relationships><Relationship Id="s" Type="{rel}/worksheet" Target="s.xml"/></Relationships>"#);
    let names = if mutate_rows { b"".as_slice() } else { payload };
    let rows = if mutate_rows { payload } else { b"<row><c><v>1</v></c></row>".as_slice() };
    let wb = [br#"<workbook><sheets><sheet name="S" id="s"/></sheets><definedNames>"#.as_slice(), names, b"</definedNames></workbook>"].concat();
    let sheet = [b"<worksheet><sheetData>".as_slice(), rows, b"</sheetData></worksheet>"].concat();
    for (part, xml) in [("/_rels/.rels", root.as_bytes()), ("/w.xml", &wb), ("/_rels/w.xml.rels", rels.as_bytes()), ("/s.xml", &sheet)] {
        archive.add_with(part, xml, Some(false)).ok()?;
    }
    archive.finish().ok()
}
