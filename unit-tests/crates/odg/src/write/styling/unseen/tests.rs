use std::borrow::Cow;
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Row, Section, Sheet, Value};

use super::shown;

fn number(value: &str) -> Cell {
    Cell::constant(Value::from_text(value))
}

/// A sheet of the fill and line patterns 1 and a gradient, with a section of one row for each pair of flags: no fill, no line.
fn picture(sections: &[(bool, bool)]) -> Sheet {
    let mut sheet = Sheet::default();
    for name in ["FillPattern", "LinePattern", "FillGradientEnabled"] {
        sheet.cells.insert(CellName::new(name), number("1"));
    }
    for (ix, (no_fill, no_line)) in sections.iter().enumerate() {
        let mut section = Section::new("Geometry", Some(u32::try_from(ix).unwrap()));
        for (name, on) in [("NoFill", no_fill), ("NoLine", no_line)] {
            section.cells.insert(CellName::new(name), number(if *on { "1" } else { "0" }));
        }
        section.rows.push(Arc::new(Row { row_type: Some(Arc::from("RelLineTo")), ix: Some(1), ..Row::default() }));
        sheet.sections.push(Arc::new(section));
    }
    sheet
}

/// The patterns the style of the picture is written from, and whether its gradient is on.
fn patterns(sections: &[(bool, bool)], read: bool) -> (&'static str, &'static str, bool) {
    let own = picture(sections);
    let look = shown(&own, Cow::Borrowed(&own), read);
    let of = |name: &str| if look.cells.get(name).unwrap().value.as_ref().unwrap().text() == "0" { "none" } else { "solid" };
    (of("FillPattern"), of("LinePattern"), look.cells.contains_key("FillGradientEnabled"))
}

#[test]
fn a_picture_has_the_fill_and_the_line_its_outline_shows() {
    assert_eq!(patterns(&[], false), ("none", "none", false));
    assert_eq!(patterns(&[(true, true)], false), ("none", "none", false));
    assert_eq!(patterns(&[(true, false)], false), ("none", "solid", false));
    assert_eq!(patterns(&[(false, true), (true, false)], false), ("solid", "solid", true));
}

/// A frame of a file has no outline, and its border is the file's: only a picture whose outline rides in the data is judged by it.
#[test]
fn a_frame_read_from_a_file_with_no_outline_keeps_its_border() {
    assert_eq!(patterns(&[], true), ("solid", "solid", true));
    assert_eq!(patterns(&[(true, true)], true), ("none", "none", false));
}
