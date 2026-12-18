use diacraft_opc::xml::{El, parse};

use super::*;

const NOW: Option<&str> = Some("2026-12-12T18:30:00Z");

/// The elements of a part, each as its name and its text.
fn fields(xml: &str) -> Vec<(String, String)> {
    parse(xml.as_bytes()).unwrap().elements().map(|el| (el.name.clone(), el.text())).collect()
}

fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter().map(|(name, text)| ((*name).to_owned(), (*text).to_owned())).collect()
}

/// Every property is in its place, unchanged.
#[test]
fn every_property_is_written_as_it_is() {
    let properties = Properties {
        title: "Garden plan",
        subject: Some("Beds"),
        author: Some("Ada Example"),
        keywords: Some("soil, sun"),
        comments: Some("First draft"),
        category: Some("Plans"),
        language: Some("en-GB"),
        last_editor: Some("Ben Example"),
        last_printed: Some("2026-11-20T08:00:00Z"),
        created: Some("2026-11-03T09:15:00Z"),
        manager: Some("Cy Example"),
        company: Some("Example Works"),
        hyperlink_base: Some("https://example.org/"),
        custom: Vec::new(),
        exported_at: NOW,
    };
    assert_eq!(
        fields(&core(&properties)),
        pairs(&[
            ("dc:title", "Garden plan"),
            ("dc:subject", "Beds"),
            ("dc:creator", "Ada Example"),
            ("cp:keywords", "soil, sun"),
            ("dc:description", "First draft"),
            ("cp:lastModifiedBy", "Ben Example"),
            ("cp:lastPrinted", "2026-11-20T08:00:00Z"),
            ("dcterms:created", "2026-11-03T09:15:00Z"),
            ("dcterms:modified", "2026-12-12T18:30:00Z"),
            ("cp:category", "Plans"),
            ("dc:language", "en-GB"),
        ])
    );
    assert_eq!(
        fields(&app_end(app(&properties), 4, 1)),
        pairs(&[
            ("Manager", "Cy Example"),
            ("Company", "Example Works"),
            ("HyperlinkBase", "https://example.org/"),
            ("Application", "DiaCraft"),
            ("Slides", "4"),
            ("HiddenSlides", "1"),
        ])
    );
}

#[test]
fn an_empty_value_is_written_and_a_missing_one_is_not() {
    let properties = Properties { category: Some(""), ..Properties::default() };
    assert_eq!(fields(&core(&properties)), pairs(&[("dc:title", ""), ("cp:category", "")]), "with no clock there is no time either");
    assert_eq!(fields(&app_end(app(&properties), 1, 0)), pairs(&[("Application", "DiaCraft"), ("Slides", "1"), ("HiddenSlides", "0")]));
}

/// A date the schema does not take is not written, and one it takes is not touched.
#[test]
fn a_date_that_is_none_gives_way_to_the_time_of_the_export() {
    let dates = |created, last_printed| {
        fields(&core(&Properties { created: Some(created), last_printed: Some(last_printed), exported_at: NOW, ..Properties::default() }))
    };
    let now = "2026-12-12T18:30:00Z";
    assert_eq!(dates("yesterday", "2026-11-20"), pairs(&[("dc:title", ""), ("dcterms:created", now), ("dcterms:modified", now)]));
    assert_eq!(
        dates("2026-11-03T09:15:00.5", "never"),
        pairs(&[("dc:title", ""), ("dcterms:created", "2026-11-03T09:15:00.5"), ("dcterms:modified", now)])
    );
}

#[test]
fn a_text_holds_what_xml_can_and_a_space_for_the_rest() {
    let xml = core(&Properties { title: "A\u{7}B <&> \"C\"\r\nD\tE", ..Properties::default() });
    assert_eq!(fields(&xml), pairs(&[("dc:title", "A B <&> \"C\"\r\nD\tE")]));
}

/// The rows of a part of custom properties: number, name, type and value.
fn rows(custom: &Custom) -> Vec<(String, String, String, String)> {
    let root = parse(custom.part.as_deref().unwrap().as_bytes()).unwrap();
    root.elements()
        .map(|el: &El| {
            assert_eq!(el.attr("fmtid"), Some("{D5CDD505-2E9C-101B-9397-08002B2CF9AE}"));
            assert_eq!(el.attrs.len(), 3, "no other attribute");
            let value = el.elements().next().unwrap();
            (el.attr("pid").unwrap().to_owned(), el.attr("name").unwrap().to_owned(), value.name.clone(), value.text())
        })
        .collect()
}

fn row(pid: &str, name: &str, value_type: &str, value: &str) -> (String, String, String, String) {
    (pid.to_owned(), name.to_owned(), value_type.to_owned(), value.to_owned())
}

/// The custom properties with a place, numbered from 2, and the names of the others.
#[test]
fn custom_properties_are_typed_and_the_rest_are_named() {
    let of = |name, kind, value| CustomProperty { name, kind, value };
    let made = custom(&[
        of("Plot", Some(CustomKind::Text), "12 b"),
        of("Beds", Some(CustomKind::Number), "7"),
        of("Area", Some(CustomKind::Number), "18.5"),
        of("Fenced", Some(CustomKind::YesNo), "true"),
        of("Planted", Some(CustomKind::Date), "2026-04-01T00:00:00Z"),
        of("plot", Some(CustomKind::Text), "13"),
        of("Parts", None, ""),
        of("", Some(CustomKind::Text), "no name"),
    ]);
    assert_eq!(
        rows(&made),
        [
            row("2", "Plot", "vt:lpwstr", "12 b"),
            row("3", "Beds", "vt:i4", "7"),
            row("4", "Area", "vt:r8", "18.5"),
            row("5", "Fenced", "vt:bool", "true"),
            row("6", "Planted", "vt:filetime", "2026-04-01T00:00:00Z"),
        ]
    );
    assert_eq!(made.left_out, ["plot", "Parts", ""]);
}

#[test]
fn a_value_that_does_not_read_as_its_kind_is_a_text() {
    for (kind, value, expected) in [
        (CustomKind::Number, "2147483647", ("i4", "2147483647")),
        (CustomKind::Number, "-2147483648.0", ("i4", "-2147483648")),
        (CustomKind::Number, "2147483648", ("r8", "2147483648")),
        (CustomKind::Number, "1e3", ("i4", "1000")),
        (CustomKind::Number, "-.5E-3", ("r8", "-.5E-3")),
        (CustomKind::Number, "inf", ("lpwstr", "inf")),
        (CustomKind::Number, "1e999", ("lpwstr", "1e999")),
        (CustomKind::Number, "seven", ("lpwstr", "seven")),
        (CustomKind::Number, "", ("lpwstr", "")),
        (CustomKind::YesNo, "0", ("bool", "false")),
        (CustomKind::YesNo, "maybe", ("lpwstr", "maybe")),
        (CustomKind::Date, "2026-04-01", ("lpwstr", "2026-04-01")),
        (CustomKind::Text, " <a> ", ("lpwstr", " &lt;a&gt; ")),
    ] {
        assert_eq!(typed(kind, value), (expected.0, expected.1.to_owned()), "{kind:?} {value:?}");
    }
}

#[test]
fn no_custom_property_is_no_part() {
    let made = custom(&[CustomProperty { name: "Parts", kind: None, value: "" }]);
    assert!(made.part.is_none());
    assert_eq!(made.left_out, ["Parts"]);
}

/// Past the most a deck holds the rest are left out, and the names kept are 20.
#[test]
fn custom_properties_past_the_most_are_left_out() {
    let names: Vec<String> = (0..MAX_CUSTOM + 30).map(|n| format!("Property {n}")).collect();
    let list: Vec<CustomProperty<'_>> = names.iter().map(|name| CustomProperty { name, kind: Some(CustomKind::Text), value: "x" }).collect();
    let made = custom(&list);
    assert_eq!(rows(&made).len(), MAX_CUSTOM);
    assert_eq!(made.left_out, names[MAX_CUSTOM..MAX_CUSTOM + 20]);
}
