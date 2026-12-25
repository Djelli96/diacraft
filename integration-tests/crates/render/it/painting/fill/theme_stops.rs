//! **A gradient's themed rows on a shape with no theme**: the style `Theme` holds ten themed rows in
//! `FillGradient` and in `LineGradient`, which a shape with stops of its own inherits. With no theme selected the theme's list is empty, so a row whose
//! colour is the theme's is no stop; under a theme the rows are the theme's.
//!
//! Each shape is a 2 by 2 inch square at (1, 1) with a linear gradient along x, so the pixel at `x` is at `t = (x - 1) / 2`. Every drawing holds a theme
//! part: what counts is the theme the shape selects, not the file.

use diacraft_doc::{Cell, CellAddr, Document, RowKey, Value};
use diacraft_testkit::build::{ShapeBuilder, StyleBuilder};
use diacraft_testkit::theme::ThemeXml;

use crate::support::*;

const FIVE: [&str; 5] = ["ThemeIndex", "ColorSchemeIndex", "EffectSchemeIndex", "ConnectorSchemeIndex", "FontSchemeIndex"];

/// The style `Theme`: the page's scheme, fill entry 4 (three gradient stops) for a themed page, and ten themed rows in each gradient section.
fn theme_style() -> StyleBuilder {
    let mut style = FIVE.iter().fold(StyleBuilder::new().name("Theme").links(Some(0), Some(0), Some(0)), |s, n| s.cell(n, "65534"));
    style = style.cell("QuickStyleFillColor", "2").cell("QuickStyleFillMatrix", "4");
    for section in ["FillGradient", "LineGradient"] {
        for ix in 0..10 {
            for name in ["GradientStopColor", "GradientStopColorTrans", "GradientStopPosition"] {
                let addr = CellAddr::in_row(section, None, RowKey::Ix(ix), name);
                style = style.set(addr, Cell::with_formula("THEMEVAL()", Some(Value::from_text("Themed"))));
            }
        }
    }
    style
}

/// These stops of its own `(row, colour, position)` in `section`.
fn stops(sb: ShapeBuilder, section: &str, rows: &[(u32, &str, f64)]) -> ShapeBuilder {
    rows.iter().fold(sb, |sb, (ix, colour, position)| {
        let key = RowKey::Ix(*ix);
        sb.row_cell(section, None, key.clone(), "GradientStopColor", colour)
            .row_cell(section, None, key.clone(), "GradientStopColorTrans", "0")
            .row_cell(section, None, key, "GradientStopPosition", &position.to_string())
    })
}

/// The square that follows the style, filled with a gradient along x whose rows of its own are `rows`, with no outline.
fn filled(rows: &[(u32, &str, f64)]) -> ShapeBuilder {
    let sb = rect(1, 1.0, 1.0, 2.0, 2.0)
        .links(Some(1), Some(1), Some(0))
        .cell("LinePattern", "0")
        .cell("FillGradientEnabled", "1")
        .cell("FillGradientDir", "0")
        .cell("FillGradientAngle", "0");
    stops(sb, "FillGradient", rows)
}

/// The square that follows the style with a thick outline in a gradient along x whose rows of its own are `rows`, with no fill.
fn outlined(rows: &[(u32, &str, f64)]) -> ShapeBuilder {
    let sb = rect(1, 1.0, 1.0, 2.0, 2.0)
        .links(Some(1), Some(1), Some(0))
        .cell("FillPattern", "0")
        .cell("LineWeight", "0.2")
        .cell("LineGradientEnabled", "1")
        .cell("LineGradientDir", "0")
        .cell("LineGradientAngle", "0");
    stops(sb, "LineGradient", rows)
}

/// The drawing of one shape on a page whose scheme cells are `scheme`, with none when `scheme` is empty.
fn drawing(shape: ShapeBuilder, scheme: &str) -> Document {
    let mut sheet = page(4.0, 4.0);
    if !scheme.is_empty() {
        sheet = FIVE.iter().fold(sheet, |p, n| p.cell(n, scheme));
    }
    let mut doc = base().style(1, theme_style()).page(1, sheet.shape(shape)).build();
    doc.themes.push(ThemeXml::default().part());
    doc
}

/// Asserts the pixel at column `x` through the middle of the square.
#[track_caller]
fn check(pic: &Pic, x: f64, rgb: (u8, u8, u8)) {
    assert!(pic.is(x, 2.0, rgb, 14), "at x = {x}: {:?}, wanted {rgb:?}", pic.at(x, 2.0));
}

#[test]
fn a_shape_with_two_stops_of_its_own_draws_exactly_those_two() {
    let pic = draw(&drawing(filled(&[(0, "#FFFFFF", 0.0), (1, "#0000FF", 1.0)]), ""));
    check(&pic, 1.1, (242, 242, 255));
    check(&pic, 2.0, (127, 127, 255));
    check(&pic, 2.9, (13, 13, 255));
}

#[test]
fn a_shape_with_three_stops_of_its_own_draws_exactly_those_three() {
    let pic = draw(&drawing(filled(&[(0, "#FFFFFF", 0.0), (1, "#00FF00", 0.5), (2, "#0000FF", 1.0)]), ""));
    check(&pic, 1.5, (127, 255, 127));
    check(&pic, 2.5, (0, 127, 127));
}

#[test]
fn a_shape_with_one_row_of_its_own_past_the_first_is_that_colour_from_end_to_end() {
    let pic = draw(&drawing(filled(&[(1, "#0000FF", 1.0)]), ""));
    for x in [1.1, 2.0, 2.9] {
        check(&pic, x, (0, 0, 255));
    }
}

#[test]
fn a_shape_with_no_rows_of_its_own_paints_its_two_fill_colours() {
    let shape = filled(&[]).cell("FillForegnd", "#FF0000").cell("FillBkgnd", "#0000FF");
    let pic = draw(&drawing(shape, ""));
    check(&pic, 1.1, (242, 0, 13));
    check(&pic, 2.9, (13, 0, 242));
}

#[test]
fn an_outline_takes_its_own_stops_and_no_black_ones() {
    let pic = draw(&drawing(outlined(&[(0, "#FF0000", 0.0), (1, "#0000FF", 1.0)]), ""));
    // The bottom edge of the square.
    assert!(pic.is(1.1, 1.0, (242, 0, 13), 14), "{:?}", pic.at(1.1, 1.0));
    assert!(pic.is(2.9, 1.0, (13, 0, 242), 14), "{:?}", pic.at(2.9, 1.0));
}

#[test]
fn a_shape_that_selects_a_theme_keeps_the_themes_rows_as_before() {
    // Stops at 0 and 0.4 of its own: the third row is the theme's third stop, a dark blue at 1, so the right side is not the pure blue of the second.
    let rows: &[(u32, &str, f64)] = &[(0, "#FFFFFF", 0.0), (1, "#0000FF", 0.4)];
    let by_the_page = draw(&drawing(filled(rows), "40"));
    let by_its_own_cells = draw(&drawing(FIVE.iter().fold(filled(rows), |sb, n| sb.cell(n, "40")), ""));
    for pic in [by_the_page, by_its_own_cells] {
        let p = pic.at(2.8, 2.0);
        assert!(p[2] < 180 && p[0] < 40, "the theme's third stop: {p:?}");
    }
}
