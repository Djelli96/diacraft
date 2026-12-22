//! A page DiaCraft wrote as SVG, read back into shapes: the paper, the shapes with their places and paint, both kinds of gradient, text with
//! an x for every letter, a group, and the names the writer puts in each shape's `<title>`. What a paste of the program's own picture gets.

use diacraft_doc::{Document, RowKey, Shape, ShapeType};
use diacraft_render::Renderer;
use diacraft_svg::read::{Feature, ReadError};
use diacraft_svg::{SvgOptions, export_page};
use diacraft_testkit::build::ShapeBuilder;

use crate::read_support::*;
use crate::support::{geometry_of, one_page, rect, shape_at};

fn written(doc: &Document) -> String {
    let out = export_page(&mut Renderer::new(), doc, 1, &SvgOptions::default()).expect("exports");
    String::from_utf8(out.bytes).expect("an SVG file in UTF-8")
}

fn stops(mut sb: ShapeBuilder, list: &[(&str, f64)]) -> ShapeBuilder {
    for (i, (color, pos)) in list.iter().enumerate() {
        let row = RowKey::Ix(i as u32);
        sb = sb
            .row_cell("FillGradient", None, row.clone(), "GradientStopColor", color)
            .row_cell("FillGradient", None, row.clone(), "GradientStopColorTrans", "0")
            .row_cell("FillGradient", None, row, "GradientStopPosition", &pos.to_string());
    }
    sb
}

/// A page of the kinds of thing DiaCraft draws, on a page of 4 by 4 inches.
fn drawn() -> Document {
    let boxed =
        rect(1, 0.5, 0.5, 1.0, 1.0).named("Box", "Box").cell("FillForegnd", "#FF0000").cell("LineColor", "#0000FF").cell("LineWeight", "0.02");
    let roof = geometry_of(
        shape_at(2, 2.0, 0.5, 1.5, 1.0),
        vec![("MoveTo", vec![("X", 0.0), ("Y", 0.0)]), ("LineTo", vec![("X", 0.75), ("Y", 1.0)]), ("LineTo", vec![("X", 1.5), ("Y", 0.0)])],
    )
    .named("Roof", "Roof")
    .cell("FillPattern", "0")
    .cell("LineColor", "#008000");
    let label = rect(3, 0.5, 2.9, 3.0, 0.8)
        .named("Label", "Label")
        .cell("FillPattern", "0")
        .cell("LinePattern", "0")
        .text("Hello world")
        .row_cell("Character", None, RowKey::Ix(0), "Size", "0.25")
        .row_cell("Character", None, RowKey::Ix(0), "Color", "#00AA00");
    let linear = stops(
        rect(4, 2.5, 1.8, 1.0, 0.5)
            .named("Linear", "Linear")
            .cell("LinePattern", "0")
            .cell("FillGradientEnabled", "1")
            .cell("FillGradientDir", "0")
            .cell("FillGradientAngle", "0"),
        &[("#FF0000", 0.0), ("#0000FF", 1.0)],
    );
    let radial = stops(
        rect(5, 0.2, 1.8, 0.8, 0.5).named("Radial", "Radial").cell("LinePattern", "0").cell("FillGradientEnabled", "1").cell("FillGradientDir", "3"),
        &[("#FFFFFF", 0.0), ("#000000", 1.0)],
    );
    let group = shape_at(6, 1.4, 1.8, 0.8, 0.5)
        .named("Pair", "Pair")
        .group()
        .cell("FillPattern", "0")
        .cell("LinePattern", "0")
        .child(rect(7, 0.0, 0.0, 0.3, 0.3).named("Small", "Small"))
        .child(rect(8, 0.5, 0.2, 0.3, 0.3).named("Other", "Other"));
    one_page(vec![boxed, roof, label, linear, radial, group])
}

/// The title a shape's alt text holds.
fn title(shape: &Shape) -> Option<String> {
    shape
        .sheet
        .sections
        .iter()
        .filter(|s| s.name.as_str() == "User")
        .flat_map(|s| s.rows.iter())
        .find(|r| r.name.as_deref() == Some("visAltText"))?
        .cells
        .get("Value")?
        .value
        .as_ref()
        .map(|v| v.text().to_owned())
}

/// The shape of the selection whose alt title is `name`, among those at the top.
fn titled<'a>(shapes: &[&'a Shape], name: &str) -> &'a Shape {
    shapes.iter().copied().find(|s| title(s).as_deref() == Some(name)).unwrap_or_else(|| panic!("no shape titled {name}"))
}

#[test]
fn a_page_the_program_wrote_comes_back_with_the_paper_and_its_shapes_in_order() {
    let svg = written(&drawn());
    let s = ok(&svg);
    close(s.size.0, 4.0, "the width");
    close(s.size.1, 4.0, "the height");
    let shapes = top(&s);
    let titles: Vec<_> = shapes.iter().map(|sh| title(sh)).collect();
    let want = [None, Some("Box"), Some("Roof"), Some("Label"), Some("Linear"), Some("Radial"), Some("Pair")];
    assert_eq!(titles, want.map(|t| t.map(str::to_owned)), "the paper first, then each shape in the page's order");
    // The paper is a white rectangle the size of the page with no line.
    let paper = shapes[0];
    close(num(&paper.sheet, "Width"), 4.0, "the paper's width");
    close(num(&paper.sheet, "Height"), 4.0, "the paper's height");
    close(num(&paper.sheet, "PinX"), 2.0, "the paper's PinX");
    close(num(&paper.sheet, "PinY"), 2.0, "the paper's PinY");
    assert_eq!(txt(&paper.sheet, "FillForegnd").to_ascii_uppercase(), "#FFFFFF");
    close(num(&paper.sheet, "LinePattern"), 0.0, "the paper has no line");
    // A shape that is one fill and one line is one shape, not a group around one.
    assert_eq!(titled(&shapes, "Box").kind, ShapeType::Shape);
    assert_eq!(titled(&shapes, "Roof").kind, ShapeType::Shape);
    assert_eq!(titled(&shapes, "Label").kind, ShapeType::Shape);
    s.document.validate().expect("a valid model");
}

#[test]
fn the_shapes_keep_their_frames_paint_and_text() {
    let s = ok(&written(&drawn()));
    let shapes = top(&s);
    // The writer rounds a coordinate to a thousandth of a pixel.
    let near_paper = |got: f64, want: f64, what: &str| assert!((got - want).abs() < 1.0e-4, "{what}: {got}, wanted {want}");
    let boxed = titled(&shapes, "Box");
    near_paper(num(&boxed.sheet, "Width"), 1.0, "Width");
    near_paper(num(&boxed.sheet, "Height"), 1.0, "Height");
    near_paper(num(&boxed.sheet, "PinX"), 1.0, "PinX");
    near_paper(num(&boxed.sheet, "PinY"), 1.0, "PinY");
    assert_eq!(txt(&boxed.sheet, "FillForegnd").to_ascii_uppercase(), "#FF0000");
    assert_eq!(txt(&boxed.sheet, "LineColor").to_ascii_uppercase(), "#0000FF");
    near_paper(num(&boxed.sheet, "LineWeight"), 0.02, "LineWeight");
    let roof = titled(&shapes, "Roof");
    let ends = page_ends(&[roof]);
    for want in [(2.0, 0.5), (2.75, 1.5), (3.5, 0.5)] {
        assert!(ends.iter().any(|p| (p.0 - want.0).abs() < 1.0e-4 && (p.1 - want.1).abs() < 1.0e-4), "{want:?} among {ends:?}");
    }
    close(num(&roof.sheet, "FillPattern"), 0.0, "an open line stays unfilled");
    close(num(&roof.sheet, "LinePattern"), 1.0, "its line");
    let label = titled(&shapes, "Label");
    assert_eq!(text_of(label), "Hello world", "one editable run of text, not outlines or letters");
    near_paper(row_num(&label.sheet, "Character", 0, "Size").expect("a size"), 0.25, "the size");
    assert_eq!(row_txt(&label.sheet, "Character", 0, "Color").expect("a colour").to_ascii_uppercase(), "#00AA00");
    // It sits where the shape's text sat: inside the box from (0.5, 2.9) to (3.5, 3.7).
    let sheet = &label.sheet;
    let (left, bottom) = (num(sheet, "PinX") - num(sheet, "LocPinX"), num(sheet, "PinY") - num(sheet, "LocPinY"));
    let top_edge = bottom + num(sheet, "Height");
    assert!(left > 0.5 && left < 2.0 && top_edge < 3.7 && top_edge > 3.0, "left {left}, top {top_edge}");
}

#[test]
fn the_gradients_and_the_group_come_back_editable() {
    let s = ok(&written(&drawn()));
    let shapes = top(&s);
    let linear = titled(&shapes, "Linear");
    close(num(&linear.sheet, "FillGradientEnabled"), 1.0, "a gradient");
    let colour = |sheet: &diacraft_doc::Sheet, ix| row_txt(sheet, "FillGradient", ix, "GradientStopColor").expect("a stop").to_ascii_uppercase();
    assert_eq!((colour(&linear.sheet, 0), colour(&linear.sheet, 1)), ("#FF0000".to_owned(), "#0000FF".to_owned()));
    let radial = titled(&shapes, "Radial");
    close(num(&radial.sheet, "FillGradientEnabled"), 1.0, "a gradient");
    assert!(s.notes.iter().any(|n| n.kind == diacraft_svg::read::NoteKind::RadialGradient), "{:?}", s.notes);
    let pair = titled(&shapes, "Pair");
    assert_eq!(pair.kind, ShapeType::Group);
    let members: Vec<_> = pair.children.iter().collect();
    assert_eq!(members.iter().map(|m| title(m)).collect::<Vec<_>>(), vec![Some("Small".to_owned()), Some("Other".to_owned())]);
    assert!(members.iter().all(|m| m.kind == ShapeType::Shape));
}

#[test]
fn what_the_export_draws_with_a_clip_that_cuts_is_refused_whole() {
    let hatched = rect(1, 1.0, 1.0, 2.0, 1.0).cell("FillPattern", "6").cell("FillBkgnd", "#FFFFFF");
    // A square gradient from a corner is drawn as bands that reach past the shape.
    let square = |dir: &str| {
        stops(
            rect(1, 1.0, 1.0, 2.0, 1.0).cell("LinePattern", "0").cell("FillGradientEnabled", "1").cell("FillGradientDir", dir),
            &[("#FFFFFF", 0.0), ("#000000", 1.0)],
        )
    };
    for shape in [hatched, square("8")] {
        assert_eq!(refused(&written(&one_page(vec![shape]))), ReadError::Unsupported { features: vec![Feature::ClipPath] });
    }
    // From the middle the bands stay within the shape: the clip changes nothing, and the bands come back as shapes.
    let centred = ok(&written(&one_page(vec![square("10")])));
    assert!(all_shapes(&centred.document, centred.page).len() > 3, "the bands");
}
