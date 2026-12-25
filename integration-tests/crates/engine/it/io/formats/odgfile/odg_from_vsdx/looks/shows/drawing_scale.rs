//! The markup of a drawing with a scale is on paper: every place and size is divided by the scale, letters, line widths and paddings are as they are, and `settings.xml` says
//! the scale. What the drawing holds comes back in its own lengths, from DiaCraft's file, from one that another program changed and from one that another program made.

use diacraft_doc::Document;
use diacraft_testkit::package::{PageSpec, VsdxBuilder};
use serde_json::json;

use super::super::super::{Trip, cells, lines, rect, root_style, shape, value};
use crate::run;
use crate::support::odg_build::{Dir, Drawing, content_of, open_bytes_in, part_bytes, part_of, read_back, rect as frame};

/// A page of 85 by 110 inches of which 10 stand for 1 on paper, or as `scale` says: paper, then drawing.
fn page(id: u32, scale: (f64, f64), shapes: &str) -> PageSpec {
    let sheet = cells(&[
        ("PageWidth", 85.0, ""),
        ("PageHeight", 110.0, ""),
        ("PageScale", scale.0, ""),
        ("DrawingScale", scale.1, ""),
        ("DrawingScaleType", 3.0, ""),
    ]);
    PageSpec::new(id, &format!("Page-{id}")).sheet(&sheet).shapes(shapes)
}

/// A drawing of one page of the shapes, ten to one.
fn scaled(shapes: &str) -> Vec<u8> {
    VsdxBuilder::new().styles(&root_style("")).page(page(1, (1.0, 10.0), shapes)).build()
}

/// A box of 30 by 10 inches at (25, 80) with a line of 0.05 inch, an outline of plain numbers and words.
fn wide(id: u32) -> String {
    let frame = cells(&[
        ("PinX", 25.0, ""),
        ("PinY", 80.0, ""),
        ("Width", 30.0, ""),
        ("Height", 10.0, ""),
        ("LocPinX", 15.0, "Width*0.5"),
        ("LocPinY", 5.0, "Height*0.5"),
        ("LineWeight", 0.05, ""),
        ("Rounding", 2.0, ""),
        ("LeftMargin", 0.1, ""),
    ]);
    let outline = lines(&[(0.0, 0.0), (30.0, 0.0), (30.0, 10.0), (0.0, 10.0), (0.0, 0.0)]);
    let size = r#"<Section N="Character"><Row IX="0"><Cell N="Size" V="0.25"/></Row></Section>"#;
    shape(id, r#"Type="Shape""#, &format!("{frame}{outline}{size}<Text>made words</Text>"))
}

/// The length in inches that the first attribute `name` of the element at `mark` says.
fn inches(part: &str, mark: &str, name: &str) -> f64 {
    let tag = part[part.find(mark).unwrap_or_else(|| panic!("no {mark} in {part}"))..].split('>').next().unwrap();
    let text = tag.split(&format!(" {name}=\"")).nth(1).unwrap_or_else(|| panic!("no {name} in {tag}")).split('"').next().unwrap();
    let digits = text.trim_end_matches(char::is_alphabetic);
    let per_inch = match &text[digits.len()..] {
        "in" => 1.0,
        "cm" => 2.54,
        "mm" => 25.4,
        "pt" => 72.0,
        other => panic!("{other} in {text}"),
    };
    digits.parse::<f64>().unwrap() / per_inch
}

/// The scale the settings say: paper, then drawing.
fn said(bytes: &[u8]) -> Option<(String, String)> {
    let settings = part_of(bytes, "settings.xml");
    let of = |name: &str| Some(settings.split_once(&format!("config:name=\"{name}\""))?.1.split_once('>')?.1.split('<').next()?.to_owned());
    of("ScaleNumerator").zip(of("ScaleDenominator"))
}

#[track_caller]
fn near(made: f64, right: f64, what: &str) {
    assert!((made - right).abs() < 1e-6, "{what}: {made}, not {right}");
}

/// The frame of the shape `id`: its pin and its size.
fn place(doc: &Document, id: u32) -> [f64; 4] {
    ["PinX", "PinY", "Width", "Height"].map(|name| value(doc, id, name))
}

/// The recipe `shows-drawing-scale`: the page is 8.5 by 11, the box 3 by 1 at an inch from the left and 2.5 from the top, and the letters, the line and the padding are those of the drawing.
#[test]
fn a_drawing_of_ten_to_one_is_written_on_paper_and_comes_back_in_its_own_lengths() {
    let trip = Trip::of(&scaled(&wide(1)));
    let bytes = trip.bytes();
    let (content, styles) = (content_of(&bytes), part_of(&bytes, "styles.xml"));
    let layout = styles.find("fo:page-width=\"8.5").or_else(|| styles.find("fo:page-width=\"215.9")).or_else(|| styles.find("fo:page-width=\"21.59"));
    assert!(layout.is_some(), "{styles}");
    for (name, right) in [("svg:x", 1.0), ("svg:y", 2.5), ("svg:width", 3.0), ("svg:height", 1.0)] {
        near(inches(&content, "<draw:custom-shape", name), right, name);
    }
    near(inches(&content, "<style:graphic-properties", "svg:stroke-width"), 0.05, "the line");
    near(inches(&content, "<style:graphic-properties", "fo:padding-left"), 0.1, "the padding");
    near(inches(&content, "<style:text-properties", "fo:font-size"), 0.25, "the letters");
    assert_eq!(said(&bytes), Some(("1".to_owned(), "10".to_owned())));
    trip.same();
}

/// The same of what else holds a length: a group with a turned member, a line, a connector glued to a box, a flipped box and an outline shifted by a length.
#[test]
fn every_kind_of_shape_of_a_scaled_drawing_comes_back() {
    let box_at = |id: u32, x: f64, y: f64, more: &[(&str, f64, &str)]| {
        let frame = cells(&[
            ("PinX", x, ""),
            ("PinY", y, ""),
            ("Width", 12.0, ""),
            ("Height", 7.0, ""),
            ("LocPinX", 6.0, "Width*0.5"),
            ("LocPinY", 3.5, "Height*0.5"),
        ]);
        let outline = lines(&[(0.0, 0.0), (12.0, 0.0), (12.0, 7.0), (0.0, 7.0), (0.0, 0.0)]);
        shape(id, r#"Type="Shape""#, &format!("{frame}{}{outline}", cells(more)))
    };
    let group = {
        let frame = cells(&[
            ("PinX", 40.0, ""),
            ("PinY", 50.0, ""),
            ("Width", 30.0, ""),
            ("Height", 20.0, ""),
            ("LocPinX", 15.0, "Width*0.5"),
            ("LocPinY", 10.0, "Height*0.5"),
        ]);
        let members = box_at(6, 8.0, 5.0, &[("Angle", 0.5, "")]) + &box_at(7, 22.0, 14.0, &[]);
        shape(5, r#"Type="Group""#, &format!("{frame}<Shapes>{members}</Shapes>"))
    };
    let line = {
        let ends = cells(&[
            ("PinX", 42.5, "(BeginX+EndX)*0.5"),
            ("PinY", 20.0, "(BeginY+EndY)*0.5"),
            ("Width", 45.0, "SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"),
            ("Height", 0.0, ""),
            ("LocPinX", 22.5, "Width*0.5"),
            ("LocPinY", 0.0, "Height*0.5"),
            ("Angle", 0.0, "ATAN2(EndY-BeginY,EndX-BeginX)"),
            ("BeginX", 20.0, ""),
            ("BeginY", 20.0, ""),
            ("EndX", 65.0, ""),
            ("EndY", 20.0, ""),
        ]);
        shape(4, r#"Type="Shape""#, &format!("{ends}{}", lines(&[(0.0, 0.0), (45.0, 0.0)])))
    };
    for shapes in [
        box_at(1, 20.0, 90.0, &[("Angle", 0.7, "")]) + &box_at(2, 60.0, 90.0, &[("FlipX", 1.0, "")]),
        line,
        group,
        rect(3, 20.0, 30.0),
        box_at(1, 20.0, 90.0, &[("BevelTopType", 5.0, ""), ("BevelTopHeight", 0.05, ""), ("RotationXAngle", 0.5, "")]),
    ] {
        Trip::of(&scaled(&shapes)).same();
    }
}

/// A scale that is no ratio of whole numbers of one digit, and one below 1: the places on paper are the shortest decimals whose multiples are the drawing's own.
#[test]
fn a_drawing_of_any_scale_comes_back_to_the_last_digit() {
    for (scale, right) in [
        ((1.0, 3.0), ("1", "3")),
        ((0.75, 12.0), ("1", "16")),
        ((2.0, 1.0), ("2", "1")),
        ((0.393_700_787_401_575, 39.370_078_740_157_5), ("1", "100")),
    ] {
        let trip = Trip::of(&VsdxBuilder::new().styles(&root_style("")).page(page(1, scale, &wide(1))).build());
        assert_eq!(said(&trip.bytes()), Some((right.0.to_owned(), right.1.to_owned())), "{scale:?}");
        trip.same();
    }
}

/// **Pages of more than one scale stay in the lengths of the drawing**, for the settings hold one scale: they say none.
#[test]
fn a_drawing_whose_pages_have_more_than_one_scale_is_written_in_its_own_lengths() {
    let of = |first: (f64, f64), second: (f64, f64)| {
        Trip::of(&VsdxBuilder::new().styles(&root_style("")).page(page(1, first, &wide(1))).page(page(2, second, &wide(1))).build())
    };
    let trip = of((1.0, 10.0), (1.0, 1.0));
    near(inches(&content_of(&trip.bytes()), "<draw:custom-shape", "svg:width"), 30.0, "the box");
    assert_eq!(said(&trip.bytes()), None);
    trip.same();
    // Two that are one ratio are one scale.
    let trip = of((1.0, 10.0), (0.5, 5.0));
    near(inches(&content_of(&trip.bytes()), "<draw:custom-shape", "svg:width"), 3.0, "the box");
    trip.same();
}

/// **Another program changes the file**: a place of a formula that it rounded to its grid on paper is the drawing's own number still, and what it moved is read with the scale.
#[test]
fn a_scaled_file_that_another_program_changed_is_read_with_the_scale() {
    let place_of = |formula: &str| cells(&[("PinX", 25.0, formula)]);
    let trip = Trip::of(&scaled(&wide(1).replacen(&place_of(""), &place_of("GUARD(25 IN)"), 1)));
    let content = content_of(&trip.bytes());
    let (start, tag) = {
        let start = content.find("<draw:custom-shape").unwrap();
        (start, content[start..].split('>').next().unwrap().to_owned())
    };
    let put = |tag: &str, name: &str, made: &str| {
        let (before, rest) = tag.split_once(&format!(" {name}=\"")).unwrap();
        format!("{before} {name}=\"{made}\"{}", rest.split_once('"').unwrap().1)
    };
    let with = |tag: &str| trip.with_part("content.xml", format!("{}{tag}{}", &content[..start], &content[start + tag_len(&content, start)..]));
    // 2.541 cm in place of 2.54: a grid of a hundredth of a millimetre on paper.
    let rounded = with(&put(&tag, "svg:x", "2.541cm"));
    assert_eq!(place(&rounded, 1), [25.0, 80.0, 30.0, 10.0], "the drawing's own place");
    // An inch to the right on paper is ten.
    let moved = with(&put(&tag, "svg:x", "5.08cm"));
    let [x, y, width, height] = place(&moved, 1);
    for (made, right) in [(x, 35.0), (y, 80.0), (width, 30.0), (height, 10.0)] {
        near(made, right, "the moved box");
    }
}

/// How long the tag at `start` is, without its `>`.
fn tag_len(content: &str, start: usize) -> usize {
    content[start..].find('>').unwrap()
}

/// A drawing of another program, 1 to 50, of two boxes, as a package or as a flat file.
fn foreign(flat: bool) -> Vec<u8> {
    let items = r#"<config:config-item-set config:name="ooo:configuration-settings"><config:config-item config:name="ScaleNumerator" config:type="int">1</config:config-item><config:config-item config:name="ScaleDenominator" config:type="int">50</config:config-item></config:config-item-set>"#;
    let drawing = Drawing::new().page(&(frame("A", (2.0, 3.0, 4.0, 2.0), "a") + &frame("B", (8.0, 3.0, 4.0, 2.0), "b")));
    if flat {
        let names = r#"xmlns:config="urn:oasis:names:tc:opendocument:xmlns:config:1.0""#;
        let settings = format!("</office:meta><office:settings {names}>{items}</office:settings>");
        return drawing.flat_xml(crate::support::odg_build::DRAWING).replacen("</office:meta>", &settings, 1).into_bytes();
    }
    let part = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><office:document-settings xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:config="urn:oasis:names:tc:opendocument:xmlns:config:1.0" office:version="1.3"><office:settings>{items}</office:settings></office:document-settings>"#
    );
    drawing.file("settings.xml", part.as_bytes()).bytes()
}

/// **A file of another program at 1 to 50** opens in real size, and a save after an edit changes the box that was moved and nothing else of the drawing's markup.
#[test]
fn a_scaled_file_of_another_program_opens_in_real_size_and_is_saved_on_paper() {
    for flat in [false, true] {
        let (dir, name, bytes) = (Dir::new(), if flat { "a.fodg" } else { "a.odg" }, foreign(flat));
        let text = |bytes: &[u8]| if flat { String::from_utf8(bytes.to_vec()).unwrap() } else { content_of(bytes) };
        let mut s = open_bytes_in(&dir, name, &bytes);
        let doc = s.document().unwrap().clone();
        let sheet = &doc.pages.get(0).unwrap().sheet;
        let page = |name: &str| sheet.cell(name).unwrap().value.as_ref().unwrap().number().unwrap();
        near(page("PageWidth"), 21.0 * 50.0 / 2.54, "the page");
        near(page("PageHeight"), 29.7 * 50.0 / 2.54, "the page");
        near(page("PageLeftMargin"), 1.0 / 2.54, "a margin is on paper");
        let first = doc.pages.get(0).unwrap().shapes.get(0).unwrap().id;
        for (made, right) in place(&doc, first).into_iter().zip([4.0, 25.7, 4.0, 2.0]) {
            near(made, right * 50.0 / 2.54, "the box");
        }
        run(&mut s, "file.save", json!({}));
        assert!(dir.read(name) == bytes, "a save with no change leaves the file as it is");
        // The command takes a length on paper: a centimetre to the right.
        run(&mut s, "shape.move", json!({ "ids": [first], "dx": 1.0 / 2.54, "dy": 0.0 }));
        let said = run(&mut s, "file.save", json!({}));
        assert_eq!(said["checked"]["classes"], json!([]), "{said}");
        let (before, after) = (text(&bytes), text(&dir.read(name)));
        near(inches(&after, "<draw:custom-shape", "svg:x"), 3.0 / 2.54, "the box that was moved");
        let rest = |text: &str| text[text.find("</draw:custom-shape>").unwrap()..text.find("</draw:page>").unwrap()].to_owned();
        assert_eq!(rest(&after), rest(&before), "the other box is as it was");
        let back = read_back(&dir.read(name)).0;
        for (made, right) in place(&back, first).into_iter().zip(place(s.document().unwrap(), first)) {
            near(made, right, "the box read again");
        }
    }
}

/// **A new scale for a drawing that came from a file**: the page keeps its size on paper or its shapes theirs, as the command does, and the file says the new scale and holds the drawing.
#[test]
fn a_file_whose_drawing_is_given_another_scale_is_written_on_the_new_paper() {
    let dir = Dir::new();
    for (name, bytes) in [("a.odg", foreign(false)), ("b.odg", Trip::of(&scaled(&wide(1))).bytes())] {
        let mut s = open_bytes_in(&dir, name, &bytes);
        for (paper, drawing, right) in [(1.0, 20.0, Some("20")), (1.0, 1.0, None), (1.0, 10.0, Some("10"))] {
            run(&mut s, "page.scale", json!({ "paper": paper, "paper_unit": "cm", "drawing": drawing, "drawing_unit": "cm" }));
            let doc = s.document().unwrap().clone();
            let said = run(&mut s, "file.save", json!({}));
            assert_eq!(said["checked"]["classes"], json!([]), "{name} at {drawing}: {said}");
            let saved = dir.read(name);
            let settings = part_of(&saved, "settings.xml");
            let scale =
                settings.split_once("config:name=\"ScaleDenominator\"").map(|(_, rest)| rest.split_once('>').unwrap().1.split('<').next().unwrap());
            assert!(scale == right || (right.is_none() && scale == Some("1")), "{name} at {drawing}: {scale:?}");
            let id = doc.pages.get(0).unwrap().shapes.get(0).unwrap().id;
            let (held, back) = (place(&doc, id), place(&read_back(&saved).0, id));
            for (made, right) in back.into_iter().zip(held) {
                near(made, right, name);
            }
        }
    }
}

/// A package with no `settings.xml` has no place for a scale, so a drawing in it that is given one is written in its own lengths and holds the scale in DiaCraft's data.
#[test]
fn a_file_with_no_settings_that_is_given_a_scale_keeps_it_in_its_data() {
    let dir = Dir::new();
    let bytes = Drawing::new().page(&frame("A", (2.0, 3.0, 4.0, 2.0), "a")).bytes();
    assert!(part_bytes(&bytes, "settings.xml").is_none());
    let mut s = open_bytes_in(&dir, "a.odg", &bytes);
    run(&mut s, "page.scale", json!({ "paper": 1.0, "paper_unit": "cm", "drawing": 10.0, "drawing_unit": "cm" }));
    let doc = s.document().unwrap().clone();
    let said = run(&mut s, "file.save", json!({}));
    assert_eq!(said["checked"]["classes"], json!([]), "{said}");
    let id = doc.pages.get(0).unwrap().shapes.get(0).unwrap().id;
    for (made, right) in place(&read_back(&dir.read("a.odg")).0, id).into_iter().zip(place(&doc, id)) {
        near(made, right, "the box read again");
    }
}
