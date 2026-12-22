//! Connections worked out from glue formulas when the page holds no `Connect` element for them.
//! The page is: a rectangle 1 (2 in by 1 in at (3 in, 5 in), Connection rows 1 to 4 at the midpoints of its sides) and a 1-D rail 10
//! from (1 in, 2 in) to (7 in, 2 in), `Height` 0.25 in, with Connection rows 1 to 3 at 0, 0.5 and 1 times its `Width` on its centre line. Every vector adds its shapes to them.

use diacraft_doc::{Connect, Document};
use diacraft_opc::Package;
use diacraft_testkit::book_glue::{drawing, line, line_to, loc, offset, par, pinned, placed, rail, rectangle};
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, cell, cell_f, shape, shape_with};
use diacraft_vsdx::{OriginalBytes, WriteOptions, write_with};

use crate::read_ok;

/// A connection as (from, from cell, from part, to, to cell, to part, derived).
type Record = (u32, String, Option<u32>, u32, String, Option<u32>, bool);

/// The connections of the first page as (from, from cell, from part, to, to cell, to part, derived).
fn rows(doc: &Document) -> Vec<Record> {
    doc.pages.get(0).unwrap().connects.iter().map(row).collect()
}

fn row(c: &Connect) -> Record {
    let text = |s: &Option<std::sync::Arc<str>>| s.as_deref().unwrap_or("").to_owned();
    (c.from_sheet, text(&c.from_cell), c.from_part, c.to_sheet, text(&c.to_cell), c.to_part, c.derived)
}

fn derived(from: u32, cell: &str, part: u32, to: u32, row: u32) -> Record {
    (from, cell.to_owned(), Some(part), to, format!("Connections.X{row}"), Some(100 + row - 1), true)
}

/// The page parts of a package, each as text.
fn page_parts(bytes: &[u8]) -> Vec<String> {
    let pkg = Package::read(bytes, &diacraft_opc::Limits::default()).unwrap();
    let names: Vec<String> =
        pkg.parts().filter(|n| n.contains("/pages/page") && !n.ends_with("pages.xml") && !n.contains("_rels")).map(str::to_owned).collect();
    names.iter().map(|n| String::from_utf8(pkg.part(n).unwrap().to_vec()).unwrap()).collect()
}

// ------------------------------------------------------------------------------------------------------------------ the vectors

#[test]
fn v1_both_ends_of_a_line_glued_by_formula_are_two_connections_to_the_rectangle() {
    let (doc, _) = read_ok(&drawing(&[rectangle(), rail(), line()], None));
    assert_eq!(rows(&doc), vec![derived(2, "BeginX", 9, 1, 1), derived(2, "EndX", 12, 1, 3)], "Two connections 2 to 1, ToPart 100 and 102");
}

#[test]
fn v2_an_end_the_file_records_is_not_counted_twice() {
    let connect = r#"<Connect FromSheet="2" FromCell="BeginX" FromPart="9" ToSheet="1" ToCell="Connections.X1" ToPart="100"/>"#;
    let (doc, _) = read_ok(&drawing(&[rectangle(), rail(), line()], Some(connect)));
    let got = rows(&doc);
    assert_eq!(got.len(), 2, "Two connections, not three: {got:?}");
    assert_eq!(got[0], (2, "BeginX".to_owned(), Some(9), 1, "Connections.X1".to_owned(), Some(100), false), "the file's own record first");
    assert_eq!(got[1], derived(2, "EndX", 12, 1, 3));
}

#[test]
fn v2_a_record_naming_the_end_by_part_number_alone_is_not_counted_twice() {
    let connect = r#"<Connect FromSheet="2" FromPart="9" ToSheet="1" ToCell="Connections.X1" ToPart="100"/>"#;
    let (doc, _) = read_ok(&drawing(&[rectangle(), rail(), line()], Some(connect)));
    let got = rows(&doc);
    assert_eq!(got.len(), 2, "The begin is recorded by FromPart 9 with no FromCell, so only the end is derived: {got:?}");
    assert_eq!(got[0], (2, String::new(), Some(9), 1, "Connections.X1".to_owned(), Some(100), false), "the file's own record first");
    assert_eq!(got[1], derived(2, "EndX", 12, 1, 3));
}

#[test]
fn v3_a_pin_glued_with_an_angle_is_two_connections_to_the_rail() {
    let (doc, _) = read_ok(&drawing(&[rectangle(), rail(), pinned()], None));
    assert_eq!(
        rows(&doc),
        vec![derived(20, "PinX", 14, 10, 2), derived(20, "Angle", 13, 10, 2)],
        "two connections 20 to 10, the pin's and the angle's"
    );
}

#[test]
fn v4_a_pin_with_an_offset_is_one_connection_and_v5_a_pin_placed_by_a_cell_is_none() {
    let (doc, _) = read_ok(&drawing(&[rectangle(), rail(), offset(), placed()], None));
    assert_eq!(rows(&doc), vec![derived(30, "PinX", 14, 10, 3)], "");
}

#[test]
fn v6_an_unedited_save_writes_no_connect_element_and_a_reopen_lists_the_five_again() {
    let original = drawing(&[rectangle(), rail(), line(), pinned(), offset()], None);
    let (doc, _) = read_ok(&original);
    assert_eq!(rows(&doc).len(), 5, "2 + 2 + 1 before the save");
    let spliced = write_with(&doc, Some(&OriginalBytes { bytes: &original, baseline: Some(&doc) }), &WriteOptions::default()).unwrap();
    let modelled = write_with(&doc, None, &WriteOptions::default()).unwrap();
    for (how, written) in [("into the file", &spliced), ("from the model", &modelled)] {
        for part in page_parts(&written.bytes) {
            assert!(!part.contains("Connect "), "{how}: the saved page holds no Connect element: {part}");
        }
        let (again, _) = read_ok(&written.bytes);
        assert_eq!(rows(&again), rows(&doc), "{how}: the reopened page lists 2 + 2 + 1 connections again");
    }
    assert!(
        !spliced.rewritten.iter().any(|n| n.contains("/pages/page")),
        "an unedited save into the file leaves the page part as it was: {:?}",
        spliced.rewritten
    );
}

#[test]
fn an_edit_elsewhere_on_the_page_keeps_the_file_s_own_records_and_writes_no_derived_one() {
    let connect = r#"<Connect FromSheet="2" FromCell="BeginX" FromPart="9" ToSheet="1" ToCell="Connections.X1" ToPart="100"/>"#;
    let original = drawing(&[rectangle(), rail(), line(), pinned()], Some(connect));
    let (doc, _) = read_ok(&original);
    let mut edited = doc.clone();
    {
        let page = std::sync::Arc::make_mut(edited.pages.get_mut(0).unwrap());
        let shape = std::sync::Arc::make_mut(page.shapes.get_mut(0).unwrap());
        let sheet = std::sync::Arc::make_mut(&mut shape.sheet);
        sheet
            .set_cell(
                &diacraft_doc::CellAddr::direct("Width"),
                diacraft_doc::Cell { value: Some(diacraft_doc::Value::from_text("3")), ..Default::default() },
            )
            .unwrap();
    }
    let written = write_with(&edited, Some(&OriginalBytes { bytes: &original, baseline: Some(&doc) }), &WriteOptions::default()).unwrap();
    let parts = page_parts(&written.bytes);
    assert_eq!(parts.iter().map(|p| p.matches("<Connect ").count()).sum::<usize>(), 1, "the file's one record, and none derived: {parts:?}");
    let (again, _) = read_ok(&written.bytes);
    assert_eq!(rows(&again), rows(&doc), "the same records after a reopen");
}

// ------------------------------------------------------------------------------------------------------------------ what makes no record

#[test]
fn a_glue_to_no_shape_of_the_page_to_itself_or_to_a_row_the_target_lacks_makes_no_record() {
    for (what, line) in
        [("a shape not on the page", line_to(99, 1, 3)), ("a row the rectangle lacks", line_to(1, 5, 9)), ("the line itself", line_to(2, 1, 1))]
    {
        let (doc, _) = read_ok(&drawing(&[rectangle(), rail(), line], None));
        assert_eq!(rows(&doc), vec![], "{what}");
    }
}

#[test]
fn a_pin_whose_two_cells_name_different_rows_makes_no_record() {
    let split =
        shape(20, &[cell_f("PinX", "4", &loc(10, 2)), cell_f("PinY", "2", &loc(10, 3)), cell("Width", "0.5"), cell("Height", "0.25")].concat());
    let (doc, _) = read_ok(&drawing(&[rectangle(), rail(), split], None));
    assert_eq!(rows(&doc), vec![], "a pin whose cells name two rows is glued to neither");
}

#[test]
fn an_inherited_glue_formula_makes_no_record_and_a_master_s_rows_count_for_the_target() {
    // A master whose one shape has two Connection rows; an instance 5 of it holds none of its own, and line 2 is glued to its row 2.
    let rows_xml = r#"<Section N="Connection"><Row IX="0"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row IX="1"><Cell N="X" V="1"/><Cell N="Y" V="0"/></Row></Section>"#;
    let master = MasterSpec::new(2, "Post").shapes(&shape(1, &format!("{}{}{rows_xml}", cell("Width", "1"), cell("Height", "1"))));
    let instance = shape_with(5, r#" Master="2""#, &[cell("PinX", "6"), cell("PinY", "6")].concat());
    let glued = shape(
        2,
        &[
            cell_f("BeginX", "1", &par(5, 2)),
            cell_f("BeginY", "1", &par(5, 2)),
            cell("EndX", "0"),
            cell("EndY", "0"),
            cell("Width", "1"),
            cell("Height", "0"),
        ]
        .concat(),
    );
    let inherited = shape(3, &[r#"<Cell N="BeginX" V="1" F="Inh"/>"#, r#"<Cell N="BeginY" V="1" F="Inh"/>"#].concat());
    let bytes = VsdxBuilder::new().master(master).page(PageSpec::new(1, "Page-1").shapes(&[instance, glued, inherited].concat())).build();
    let (doc, _) = read_ok(&bytes);
    assert_eq!(rows(&doc), vec![derived(2, "BeginX", 9, 5, 2)], "the instance has its master's row 2; the inherited formula is no glue of its own");
}

#[test]
fn a_master_s_own_page_is_left_as_its_file_has_it() {
    // A master part holding a line glued by formula keeps no derived record: the rule is for pages.
    let master = MasterSpec::new(2, "Pair").shapes(&[rectangle(), line()].concat());
    let (doc, _) = read_ok(&VsdxBuilder::new().master(master).page(PageSpec::new(1, "Page-1").shapes(&rectangle())).build());
    assert!(doc.masters.iter().all(|m| m.connects.is_empty()));
}
