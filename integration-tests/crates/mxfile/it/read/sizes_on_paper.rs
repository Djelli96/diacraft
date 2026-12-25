//! A page's `pageScale` and the sizes on paper of what is on it: on a page DiaCraft wrote with a drawing scale
//! (`diacraftScaled`) the letters, the lines, the margins and the line ends are in the px of the box, so they keep their proportion to it at every scale: the model holds them as sizes on
//! paper and the box in drawing units. A draw.io file's own scale is draw.io's print scale, by which nothing is measured.

use diacraft_doc::{SectionKey, Shape};
use diacraft_mxfile::Read;

use crate::model::mapping_vectors::shapes_model::{S, close, read_with, top, vtx};

/// The scales every proportion is tried at: none, one that makes the drawing smaller, one that makes it larger, and a floor plan's.
const SCALES: [f64; 4] = [1.0, 2.0, 0.5, 50.0];

/// The cells of a shape that are sizes on paper.
const ON_PAPER: [&str; 7] = ["LineWeight", "LeftMargin", "RightMargin", "TopMargin", "BottomMargin", "ShapeShdwOffsetX", "ShapeShdwOffsetY"];

/// The cells of a shape that are lengths of the drawing and do not hang on the page's height.
const OF_THE_DRAWING: [&str; 7] = ["Width", "Height", "Rounding", "TxtWidth", "TxtHeight", "TxtLocPinY", "PinX"];

/// The page `cells` at the drawing scale `scale`, as DiaCraft writes one.
fn at_scale(scale: f64, cells: &str) -> Read {
    read_with(&format!("pageWidth=\"850\" pageHeight=\"1100\" pageScale=\"{scale}\" diacraftScaled=\"1\""), cells)
}

/// The page `cells` of a draw.io file whose print scale is `scale`.
fn printed_at(scale: f64, cells: &str) -> Read {
    read_with(&format!("pageWidth=\"850\" pageHeight=\"1100\" pageScale=\"{scale}\""), cells)
}

/// The print scale the sheet of the first page holds.
fn print_scale(read: &Read) -> Option<String> {
    let sheet = &read.doc.pages.iter().next()?.sheet;
    let row = sheet.section(&SectionKey::new("User", None))?.rows.iter().find(|row| row.name.as_deref() == Some("drawio_print_scale"))?;
    Some(row.cells.get("Value")?.value.as_ref()?.text().to_owned())
}

/// The sizes of the rows of `Character` of `shape`, in inches on paper.
fn letters(shape: &Shape) -> Vec<f64> {
    let Some(section) = shape.sheet.section(&SectionKey::new("Character", None)) else { return Vec::new() };
    section.rows.iter().filter_map(|row| row.cells.get("Size")?.value.as_ref()?.number()).collect()
}

/// What letters of `px` are on a page of `pageScale` `scale`, in inches on paper: none is smaller than a hundredth of an inch.
fn on_paper(px: f64, scale: f64) -> f64 {
    (px / 100.0 / scale).max(0.01)
}

/// Every shape of the first page, members after their group.
fn all_shapes(read: &Read) -> Vec<Shape> {
    let mut out = Vec::new();
    let mut waiting: Vec<_> = top(read).into_iter().rev().collect();
    while let Some(shape) = waiting.pop() {
        waiting.extend(shape.children.iter().rev().cloned());
        out.push(Shape::clone(&shape));
    }
    out
}

/// A connector `id` with `style`, 200 px long, with a label of its own.
fn edge(id: &str, style: &str) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"way\" style=\"{style}\" edge=\"1\" parent=\"1\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"300\" y=\"400\" as=\"sourcePoint\"/><mxPoint x=\"500\" y=\"400\" as=\"targetPoint\"/></mxGeometry></mxCell>"
    )
}

/// A label cell `id` of the connector `parent` with `style`, beside its middle.
fn beside(id: &str, parent: &str, style: &str) -> String {
    format!(
        "<mxCell id=\"{id}\" value=\"beside\" style=\"edgeLabel;{style}\" vertex=\"1\" connectable=\"0\" parent=\"{parent}\"><mxGeometry x=\"0.5\" y=\"20\" relative=\"1\" as=\"geometry\"/></mxCell>"
    )
}

/// V134, and the same cell with px as large as a person who draws on that page gives it: on a page of 50, letters of 12 px are held to the least size and letters of 600 px are not.
#[test]
fn letters_line_and_margins_keep_their_proportion_to_the_box_at_every_page_scale() {
    for (scale, by) in SCALES.into_iter().flat_map(|scale| [(scale, 1.0), (scale, scale)]) {
        let sizes = format!("fontSize={};strokeWidth={};spacing={};spacingLeft={};", 12.0 * by, 2.0 * by, 10.0 * by, 4.0 * by);
        let style = format!("rounded=0;whiteSpace=wrap;html=1;shadow=1;{sizes}");
        let read = at_scale(scale, &vtx("2", "1", &style, 100.0, 100.0, 120.0, 60.0).replace("value=\"\"", "value=\"Room\""));
        let shapes = top(&read);
        let s = S(&shapes[0]);
        close(s.n("Height"), 0.6, "the box is a length of the drawing");
        // The box as it is on paper.
        let box_height = s.n("Height") / scale;
        let share = |size: f64, px: f64, what: &str| close(size / box_height, px / 60.0, &format!("{what} at page scale {scale}, times {by}"));
        assert_eq!(letters(&shapes[0]).len(), 1);
        if (scale, by) == (50.0, 1.0) {
            close(letters(&shapes[0])[0], 0.01, "letters of 0.0024 inch on paper are held to the least size");
        } else {
            share(letters(&shapes[0])[0], 12.0 * by, "the height of the letters");
        }
        share(s.n("LineWeight"), 2.0 * by, "the line");
        share(s.n("TopMargin"), 10.0 * by, "the spacing");
        share(s.n("LeftMargin"), 14.0 * by, "the spacing at the left");
        share(s.n("ShapeShdwOffsetX"), 2.0, "the shadow to the right");
        share(-s.n("ShapeShdwOffsetY"), 3.0, "the shadow down");
    }
}

#[test]
fn the_sizes_inside_an_html_label_follow_the_page_scale() {
    for (scale, by) in SCALES.into_iter().flat_map(|scale| [(scale, 1.0), (scale, scale)]) {
        // The cell's 14 px, then 18 px, 15 pt (20 px), 2 em of the cell's size, and `font size` 6, which HTML takes as 32 px whatever the page.
        let words = format!(
            "a&lt;span style=&quot;font-size:{}px&quot;&gt;b&lt;/span&gt;&lt;b style=&quot;font-size:{}pt&quot;&gt;c&lt;/b&gt;&lt;i style=&quot;font-size:2em&quot;&gt;d&lt;/i&gt;&lt;font size=&quot;6&quot;&gt;e&lt;/font&gt;",
            18.0 * by,
            15.0 * by
        );
        let cell = vtx("2", "1", &format!("html=1;fontSize={};", 14.0 * by), 100.0, 100.0, 120.0, 60.0);
        let read = at_scale(scale, &cell.replace("value=\"\"", &format!("value=\"{words}\"")));
        let got = letters(&top(&read)[0]);
        // An `em` is a multiple of the cell's size as it is held (S-R25), so a run of 2 em is twice as large as a cell of the least size too.
        let [cell, span, bold, font] = [14.0 * by, 18.0 * by, 20.0 * by, 32.0].map(|px| on_paper(px, scale));
        // Runs of one format are one row, so runs that are all held to the least size are a row for each look.
        let mut want: Vec<(f64, &str)> = Vec::new();
        for row in [(cell, "plain"), (span, "plain"), (bold, "bold"), (2.0 * cell, "italic"), (font, "plain")] {
            if !want.contains(&row) {
                want.push(row);
            }
        }
        assert_eq!(got.len(), want.len(), "at page scale {scale}, times {by}: {got:?} for {want:?}");
        for (got, (want, look)) in got.iter().zip(want) {
            close(*got, want, &format!("a {look} run at page scale {scale}, times {by}"));
        }
    }
}

#[test]
fn a_cell_that_names_no_size_has_the_stylesheets_px_on_a_scaled_page_too() {
    let cell = vtx("2", "1", "", 100.0, 100.0, 120.0, 60.0).replace("value=\"\"", "value=\"Room\"");
    for scale in SCALES {
        let read = at_scale(scale, &format!("{cell}{}", edge("3", "")));
        let shapes = top(&read);
        close(letters(&shapes[0])[0], on_paper(12.0, scale), "a shape's 12 px");
        close(S(&shapes[0]).n("LineWeight"), 0.01 / scale, "a line of 1 px");
        close(S(&shapes[0]).n("TopMargin"), 0.02 / scale, "a spacing of 2 px");
        close(letters(&shapes[1])[0], on_paper(11.0, scale), "a connector's 11 px");
    }
}

#[test]
fn a_line_end_is_as_large_beside_its_shapes_at_every_page_scale() {
    // The size class of a mark is that of a page with no scale whose px are as large on paper.
    for (size, width) in [(6.0, 1.0), (12.0, 1.0), (10.0, 2.0), (3.0, 0.5), (30.0, 3.0)] {
        let style = |by: f64| {
            let (size, width) = (size * by, width * by);
            format!("startArrow=classic;endArrow=block;startSize={size};endSize={size};strokeWidth={width};")
        };
        let plain = at_scale(1.0, &edge("3", &style(1.0)));
        for scale in SCALES {
            let read = at_scale(scale, &edge("3", &style(scale)));
            for name in ["BeginArrowSize", "EndArrowSize", "LineWeight"] {
                let (got, want) = (S(&top(&read)[0]).n(name), S(&top(&plain)[0]).n(name));
                close(got, want, &format!("{name} of a mark of {size} px on a line of {width} px, times the page scale {scale}"));
            }
        }
    }
}

#[test]
fn every_kind_of_cell_scales_its_sizes_on_paper_and_no_length_of_the_drawing() {
    // A lane with a member, a table with a row, a picture with a border, rounded corners of a size in px, a connector with its own label, one beside it and one with a border.
    let words = |cell: String| cell.replace("value=\"\"", "value=\"Words\"");
    let picture = "shape=image;imageAspect=0;strokeColor=#FF0000;strokeWidth=3;image=data:image/svg+xml,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHdpZHRoPSI0IiBoZWlnaHQ9IjQiLz4=;";
    let cells = [
        words(vtx("lane", "1", "swimlane;startSize=30;fontSize=16;strokeWidth=2;spacing=6;", 20.0, 20.0, 300.0, 200.0)),
        words(vtx("in", "lane", "rounded=1;absoluteArcSize=1;arcSize=20;fontSize=10;shadow=1;", 40.0, 60.0, 120.0, 60.0)),
        words(vtx("table", "1", "shape=table;startSize=24;fontSize=13;strokeWidth=1.5;childLayout=tableLayout;", 340.0, 20.0, 180.0, 90.0)),
        vtx("row", "table", "shape=tableRow;horizontal=0;startSize=0;", 0.0, 24.0, 180.0, 66.0),
        words(vtx("cell", "row", "shape=partialRectangle;fontSize=9;", 0.0, 0.0, 90.0, 66.0)),
        words(vtx("pic", "1", picture, 560.0, 20.0, 100.0, 80.0)),
        edge("way", "fontSize=14;strokeWidth=2;dashed=1;dashPattern=8 4;rounded=1;arcSize=24;"),
        beside("by", "way", "fontSize=15;"),
        beside("framed", "way", "fontSize=17;labelBorderColor=#FF0000;labelBackgroundColor=#FFFFFF;"),
    ]
    .concat();
    let plain = all_shapes(&at_scale(1.0, &cells));
    assert!(plain.len() >= 9, "{} shapes", plain.len());
    for scale in SCALES {
        let scaled = all_shapes(&at_scale(scale, &cells));
        assert_eq!(scaled.len(), plain.len());
        for (at, (got, want)) in scaled.iter().zip(&plain).enumerate() {
            let (a, b) = (letters(got), letters(want));
            assert_eq!(a.len(), b.len());
            for (a, b) in a.iter().zip(&b) {
                close(*a, on_paper(*b * 100.0, scale), &format!("the letters of shape {at} at page scale {scale}"));
            }
            for name in ON_PAPER {
                assert_eq!(S(got).has(name), S(want).has(name), "{name} of shape {at}");
                if let (Some(a), Some(b)) = (S(got).o(name), S(want).o(name)) {
                    close(a * scale, b, &format!("{name} of shape {at} at page scale {scale}"));
                }
            }
            for name in OF_THE_DRAWING {
                assert_eq!(S(got).o(name), S(want).o(name), "{name} of shape {at} at page scale {scale} is a length of the drawing");
            }
            // A pattern is in line widths.
            assert_eq!(S(got).o("LinePattern"), S(want).o("LinePattern"));
        }
    }
}

#[test]
fn the_range_of_a_size_is_held_on_paper_and_cuts_none_that_is_right_there() {
    let size = |scale: f64, px: &str| {
        let cell = vtx("2", "1", &format!("html=1;fontSize={px};"), 10.0, 10.0, 120.0, 60.0);
        let read = at_scale(scale, &cell.replace("value=\"\"", "value=\"a&lt;span style=&quot;font-size:1em&quot;&gt;b&lt;/span&gt;\""));
        let got = letters(&top(&read)[0]);
        assert_eq!(got.len(), 1, "a run of 1 em is as large as its cell: {got:?}");
        got[0]
    };
    // 12 points on paper at the ends of the range of scales.
    close(size(1_000.0, "16666.67"), 0.1666667, "12 points at page scale 1,000");
    close(size(0.001, "0.0166667"), 0.166667, "12 points at page scale 0.001");
    // 1 to 500 px of a page with no scale: 0.01 to 5 inches on paper, whatever the scale and whatever the file says.
    for scale in SCALES {
        close(size(scale, "1e7"), 5.0, "the largest size");
        close(size(scale, "0"), 0.01, "the smallest size");
        close(size(scale, "-7"), 0.01, "a size below nothing");
    }
    // A hostile width of a line is a number.
    for (scale, width) in [(0.001, "1e7"), (0.001, "1e300"), (1_000.0, "1e-300"), (0.001, "-1e7")] {
        let read = at_scale(scale, &vtx("2", "1", &format!("strokeWidth={width};"), 10.0, 10.0, 120.0, 60.0));
        let weight = S(&top(&read)[0]).n("LineWeight");
        assert!(weight.is_finite() && weight >= 0.0, "{weight}");
    }
}

#[test]
fn a_print_scale_measures_nothing_on_the_page() {
    let style = "rounded=0;whiteSpace=wrap;html=1;fontSize=12;strokeWidth=2;spacing=10;shadow=1;";
    let room = vtx("2", "1", style, 100.0, 100.0, 120.0, 60.0)
        .replace("value=\"\"", "value=\"a&lt;span style=&quot;font-size:18px&quot;&gt;b&lt;/span&gt;\"");
    let cells = [room, edge("3", "startArrow=classic;endArrow=block;startSize=4;endSize=6;fontSize=13;")].concat();
    let sizes = |read: &Read| {
        let names = ON_PAPER.iter().chain(&["BeginArrowSize", "EndArrowSize"]);
        all_shapes(read).iter().map(|shape| (letters(shape), names.clone().map(|name| S(shape).o(name)).collect::<Vec<_>>())).collect::<Vec<_>>()
    };
    let plain = printed_at(1.0, &cells);
    assert_eq!(print_scale(&plain), None);
    for scale in [1.5, 2.0, 0.1, 50.0] {
        let read = printed_at(scale, &cells);
        assert_eq!(sizes(&read), sizes(&plain), "at the print scale {scale}");
        assert_eq!(print_scale(&read), Some(scale.to_string()), "at the print scale {scale}");
        // A drawing scale of DiaCraft's leaves no such row.
        assert_eq!(print_scale(&at_scale(scale, &cells)), None, "at the drawing scale {scale}");
    }
}
