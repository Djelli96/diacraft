use super::*;
use crate::limits::Limits;

#[test]
fn property_payloads_stay_charged_across_wrappers() {
    let props = [("owner".to_owned(), "Olivia".to_owned())];
    let limits = Limits { max_model_bytes: (cost::PROP_ROW_BYTES + cost::text_bytes(5) + cost::text_bytes(6)) as u64, ..Limits::default() };
    let mut b = Builder::new(&mut Document::empty(), &limits);
    let mut reading = Reading::new(&limits);
    let first = rows_of(&mut b, &mut reading, &props, |_| false, None).unwrap();
    let row = &first.section.unwrap().rows[0];
    assert_eq!(row.cells.get("Value").unwrap().value.as_ref().unwrap().text(), "Olivia");
    let paid = b.tally.bytes();
    assert_eq!(paid, 11, "the retained label and value bytes; the sheet pays the row and allocator overhead");
    let before = reading.report.work.model_items;
    let err = rows_of(&mut b, &mut reading, &props, |_| false, None).err().unwrap();
    assert_eq!(err.class, "out_of_memory");
    assert!(err.words.contains(&format!(" {} bytes", limits.max_model_bytes)), "{err}");
    assert_eq!(reading.report.work.model_items - before, 1, "refused in the preflight, before looking up the row name");
    assert_eq!(b.tally.bytes(), paid);
    assert!(rows_of(&mut b, &mut reading, &props, |_| true, None).unwrap().section.is_none());
    assert_eq!(b.tally.bytes(), paid);

    let mut fresh = Builder::new(&mut Document::empty(), &limits);
    let no_row_work = Limits { max_read_work: 1, ..limits };
    let err = rows_of(&mut fresh, &mut Reading::new(&no_row_work), &props, |_| false, None).err().unwrap();
    assert_eq!(err.class, "drawio_too_complex");
    assert!(err.words.contains(" 1 step"), "{err}");
    assert_eq!(fresh.tally.bytes(), 0, "a work refusal while making the row releases the reservation");
}

#[test]
fn tags_without_properties_are_admitted_before_making_the_row() {
    let limits = Limits { max_model_bytes: 1, ..Limits::default() };
    let mut b = Builder::new(&mut Document::empty(), &limits);
    let err = rows_of(&mut b, &mut Reading::new(&limits), &[], |_| false, Some("abc")).err().unwrap();
    assert_eq!(err.class, "out_of_memory");
    assert!(err.words.contains(" 1 byte"), "{err}");
    assert_eq!(b.tally.bytes(), 0);
}

#[test]
fn the_model_pays_once_for_added_page_property_shape_property_and_tag_bytes() {
    let drawing = |value| {
        format!(
            r#"<mxGraphModel><root><object id="0" site="{value}" animation="{value}"><mxCell/></object>
            <mxCell id="1" parent="0"/><object id="2" owner="{value}" tags="{value}" label="stable">
            <mxCell vertex="1" parent="1"><mxGeometry as="geometry" width="10" height="10"/></mxCell></object></root></mxGraphModel>"#
        )
    };
    let short = drawing("x");
    let long = drawing("xxxxxxxxx");
    let bytes = |xml: &str| crate::read(xml.as_bytes(), &Limits::default()).unwrap().report.model_bytes;
    // Eight extra bytes in each of the three retained properties: the text of a value is a block of 32 bytes in place of 24 (`cost::word`), and the text that was charged when the rows were
    // reserved is not charged again by the sheet that holds it.
    let limit = bytes(&short) + 3 * (cost::word(9) - cost::word(1)) as u64;
    assert_eq!(bytes(&long), limit);
    crate::read(long.as_bytes(), &Limits { max_model_bytes: limit, ..Limits::default() }).unwrap();
    let err = crate::read(long.as_bytes(), &Limits { max_model_bytes: limit - 1, ..Limits::default() }).unwrap_err();
    assert_eq!(err.class, "out_of_memory");
    assert!(err.words.contains(&format!(" {} bytes", limit - 1)), "{err}");
}

#[test]
fn a_row_name_is_safe_for_a_formula_and_a_digit_first_gets_an_underscore() {
    assert_eq!(safe("owner"), "owner");
    assert_eq!(safe("a.b-c d"), "a_b_c_d");
    assert_eq!(safe("caf\u{e9}"), "caf_");
    assert_eq!(safe("1x"), "_1x");
    assert_eq!(safe(""), "_");
    assert_eq!(safe(&"x".repeat(300)).len(), MAX_ROW_NAME);
    assert_eq!(safe(&"\u{e9}".repeat(300)), "_".repeat(MAX_ROW_NAME));
}

#[test]
fn a_taken_name_gets_the_next_number_free_ignoring_case_and_a_reserved_name_is_taken() {
    let limits = Limits::default();
    let mut reading = Reading::new(&limits);
    let mut names = RowNames::default();
    names.reserve("Tags");
    let got: Vec<String> = ["a", "A", "a", "a_2", "tags", "b"].iter().map(|n| names.unique(n, &mut reading).unwrap()).collect();
    assert_eq!(got, ["a", "A_2", "a_3", "a_2_2", "tags_2", "b"]);
}

#[test]
fn many_names_that_make_one_cost_a_try_each_and_not_the_numbers_before_them() {
    let limits = Limits::default();
    let mut reading = Reading::new(&limits);
    let mut names = RowNames::default();
    for _ in 0..5_000 {
        names.unique("same", &mut reading).unwrap();
    }
    assert_eq!(reading.report.work.model_items, 2 * 5_000 - 1, "the first is free at once, and every other asks for its own number");
}
