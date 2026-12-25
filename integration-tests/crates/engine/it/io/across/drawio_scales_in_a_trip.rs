//! A page with a drawing scale saved as a `.drawio` file, copied as a diagram and opened again: draw.io holds everything of
//! a cell in one kind of px, so the letters, the lines, the margins and the line ends are written as large as they are on paper times the page's scale, and are read back as they were.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SheetRef, TextPart};
use diacraft_engine::draw::copy_diagram;
use diacraft_engine::external::Kind;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use diacraft_testkit::mxfile::{ROOT_CELLS, mxfile};
use serde_json::json;

use crate::io::formats::drawiofile::drawio_paste::{paste, shapes_of};
use crate::io::formats::drawiofile::drawio_save_shapes::{cell, key_of, lines, one_page, rect, reopen, save};
use crate::run;
use crate::support::native_common::{Dir, opened, pinned};

const MM: f64 = 1.0 / 25.4;

const NONE: Scale = (1.0, 1.0, "IN", 1.0);
/// A floor plan's, in millimetres.
const PLAN: Scale = (MM, 50.0 * MM, "MM", 50.0);
/// 1/4 inch to the foot.
const ARCHITECT: Scale = (0.25, 12.0, "FT", 48.0);
const SCALES: [Scale; 6] = [NONE, PLAN, ARCHITECT, (1.0, 2.0, "IN", 2.0), (1.0, 0.5, "IN", 0.5), (50.0 * MM, MM, "MM", 0.02)];

const POINT: f64 = 1.0 / 72.0;

/// The sizes on paper of the drawing: the key that says each, the cell that has it and its px on a page with no scale. The size of the arrowhead is that of class 3 on a line of 1 point.
const SIZES: [(&str, &str, f64); 9] = [
    ("strokeWidth", "s1", 0.5 * POINT * 100.0),
    ("fontSize", "s2", 10.0 * POINT * 100.0),
    ("spacingLeft", "s2", 4.0 * POINT * 100.0),
    ("spacingRight", "s2", 4.0 * POINT * 100.0),
    ("spacingTop", "s2", 2.0 * POINT * 100.0),
    ("spacingBottom", "s2", 2.0 * POINT * 100.0),
    ("strokeWidth", "s3", POINT * 100.0),
    ("endSize", "s3", 9.0 + POINT * 100.0),
    ("strokeWidth", "s4", 0.75 * POINT * 100.0),
];

/// A page's scale: the paper and the drawing length, in inches, the unit they are shown in, and how many drawing units a paper inch is.
type Scale = (f64, f64, &'static str, f64);

/// `n` as a cell holds it.
fn text(n: f64) -> String {
    n.to_string()
}

/// A level line `id` from `x` to `x` + `w` at `y`, `weight` points thick.
fn way(id: u32, (x, y, w): (f64, f64, f64), weight: f64) -> ShapeBuilder {
    let ends = [("BeginX", x), ("BeginY", y), ("EndX", x + w), ("EndY", y), ("PinX", x + w / 2.0), ("PinY", y), ("Width", w), ("Height", 0.0)];
    let line = ends.into_iter().fold(ShapeBuilder::new(id), |shape, (name, value)| shape.cell(name, &text(value)));
    let line = line.cell("LocPinX", &text(w / 2.0)).cell("LocPinY", "0").cell("Angle", "0").cell("LinePattern", "1").cell("LineColor", "#000000");
    lines(line.cell("LineWeight", &text(weight * POINT)), 0, &[(0.0, 0.0), (w, 0.0)])
}

/// The words of a room: 10 points, and one of 14 in the same paragraph, in margins of 4 and 2 points.
fn words(shape: ShapeBuilder) -> ShapeBuilder {
    let row = |shape: ShapeBuilder, ix: u32, size: f64| {
        shape.row_cell("Character", None, RowKey::Ix(ix), "Size", &text(size * POINT)).row_cell("Character", None, RowKey::Ix(ix), "Color", "#000000")
    };
    let shape = [("LeftMargin", 4.0), ("RightMargin", 4.0), ("TopMargin", 2.0), ("BottomMargin", 2.0)]
        .into_iter()
        .fold(shape, |shape, (name, points)| shape.cell(name, &text(points * POINT)));
    let parts = vec![TextPart::Cp(0), TextPart::Chars("Living ".into()), TextPart::Cp(1), TextPart::Chars("room".into())];
    row(row(shape, 0, 10.0), 1, 14.0).text_parts(parts)
}

/// A page 11 by 8.5 inches on paper at `scale` with a wall, a room's words, a connector with a head and a dashed line, each as large and where it is on paper at every scale.
fn plan((paper, drawing, unit, k): Scale) -> PageBuilder {
    PageBuilder::new()
        .cell("PageWidth", &text(11.0 * k))
        .cell("PageHeight", &text(8.5 * k))
        .cell_u("PageScale", &text(paper), unit)
        .cell_u("DrawingScale", &text(drawing), unit)
        .shape(rect(1, 2.0 * k, 6.0 * k, 2.0 * k, 0.25 * k).cell("LineWeight", &text(0.5 * POINT)))
        .shape(words(rect(2, 5.0 * k, 6.0 * k, 2.0 * k, k)))
        .shape(way(3, (2.0 * k, 4.0 * k, 3.0 * k), 1.0).cell("EndArrow", "4").cell("EndArrowSize", "3"))
        .shape(way(4, (2.0 * k, 2.0 * k, 3.0 * k), 0.75).cell("LinePattern", "2"))
}

/// The number the key `key` of cell `id` of `xml` says.
fn px(xml: &str, id: &str, key: &str) -> f64 {
    let said = key_of(xml, id, key).unwrap_or_else(|| panic!("no {key} on {id}: {}", cell(xml, id)));
    said.parse().unwrap_or_else(|_| panic!("{key}={said}"))
}

/// The size in px that the run with a size of its own has in `xml`.
fn run_px(xml: &str) -> f64 {
    let at = xml.find("font-size:").unwrap_or_else(|| panic!("no run with a size: {xml}")) + "font-size:".len();
    xml[at..].split("px").next().and_then(|n| n.parse().ok()).expect("a size in px")
}

/// How far a size of the file may be from its true px on a page of `k` drawing units to the paper inch: what a hundredth of a px leaves, and for a page that enlarges its drawing five decimals.
fn rounding(k: f64) -> f64 {
    if k < 1.0 { 5.1e-6 } else { 0.0051 }
}

/// Holds every size on paper of `xml`, `of` being the drawing [`plan`] makes at the scale `k`, to its px on a page with no scale times `k`.
fn assert_scaled(xml: &str, k: f64, what: &str) {
    for (key, id, on_paper) in SIZES {
        let got = px(xml, id, key);
        assert!((got - on_paper * k).abs() <= rounding(k), "{what}: {key} of {id} is {got}, and {on_paper} on paper times {k}");
    }
    let (got, want) = (run_px(xml), 14.0 * POINT * 100.0 * k);
    // A size below 1 px has five decimals, and any other of a run two.
    assert!((got - want).abs() <= 0.0051, "{what}: a run of 14 points is {got}, for {want}");
}

/// The number a cell of the shape `id` on page `page` holds.
fn number(doc: &Document, page: u32, id: u32, addr: &CellAddr) -> f64 {
    let at = doc.find_shape(Owner::Page(page), id).expect("the shape");
    let found = Resolver::new(doc).resolve(&SheetRef::Shape(at), addr).unwrap_or_else(|| panic!("no cell {addr:?} of {id}"));
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap_or(0.0)
}

/// The cells of [`plan`]'s shapes that are sizes on paper, or say one.
fn on_paper() -> Vec<(u32, CellAddr)> {
    let weights = (1..=4).map(|id| (id, CellAddr::direct("LineWeight")));
    let margins = ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"].map(|name| (2, CellAddr::direct(name)));
    let letters = [0, 1].map(|ix| (2, CellAddr::in_row("Character", None, RowKey::Ix(ix), "Size")));
    let head = ["EndArrow", "EndArrowSize"].map(|name| (3, CellAddr::direct(name)));
    weights.chain(margins).chain(letters).chain(head).collect()
}

#[test]
fn every_size_on_paper_is_written_times_the_scale_of_its_page() {
    let dashes = key_of(&save(&one_page(plan(NONE))).0, "s4", "dashPattern");
    assert!(dashes.is_some());
    for scale in SCALES {
        let k = scale.3;
        let (xml, saved) = save(&one_page(plan(scale)));
        assert!(xml.contains(&format!("pageScale=\"{k}\" pageWidth=\"1100\" pageHeight=\"850\"")), "{xml}");
        // Sizes that are times a scale say so, and no others.
        assert_eq!(xml.contains("diacraftScaled=\"1\""), k != 1.0, "{xml}");
        // The lengths of the drawing are as they were: a wall 2 by a quarter inches on paper.
        let wall = format!("width=\"{}\" height=\"{}\"", 200.0 * k, (2_500.0 * k).round() / 100.0);
        assert!(cell(&xml, "s1").contains(&wall), "{wall}: {}", cell(&xml, "s1"));
        assert_scaled(&xml, k, &format!("at {k}"));
        assert_eq!(key_of(&xml, "s4", "dashPattern"), dashes, "a pattern is in line widths");
        assert!(saved.written.notes.iter().all(|note| note.class != "drawio_write_scale_dropped"), "{:?}", saved.written.notes);
    }
}

#[test]
fn a_saved_plan_opens_as_it_was_and_is_saved_again_to_the_same_bytes() {
    for scale in SCALES {
        let k = scale.3;
        let doc = one_page(plan(scale));
        let (xml, _) = save(&doc);
        let back = reopen(&xml);
        let page = back.first_foreground_page().expect("a page").id;
        for (id, addr) in on_paper() {
            let (got, want) = (number(&back, page, id, &addr), number(&doc, 1, id, &addr));
            // What the rounding of a size to a hundredth of a px leaves of it on paper: 1e-6 inches on the plan of 1:50.
            let near = 0.0051 / 100.0 / k.max(1.0);
            assert!((got - want).abs() <= near, "at {k}: {addr:?} of {id} is {got} and was {want}");
        }
        for (id, name) in [(1, "Width"), (2, "Height"), (3, "BeginX"), (3, "EndX"), (4, "Width")] {
            let addr = CellAddr::direct(name);
            let (got, want) = (number(&back, page, id, &addr), number(&doc, 1, id, &addr));
            assert!((got - want).abs() <= 0.00011, "at {k}: {name} of {id} is {got} and was {want}");
        }
        let (again, _) = save(&back);
        assert_scaled(&again, k, &format!("saved again at {k}"));
        assert_eq!(save(&reopen(&again)).0, again, "at {k}");
    }
}

#[test]
fn each_page_writes_its_sizes_by_its_own_scale() {
    // Page 0 shows a background page of a scale of its own behind it, which is a page of the file too.
    let half = (1.0, 2.0, "IN", 2.0);
    let doc = DocBuilder::new()
        .page(0, plan(PLAN).name("Plan").back_page(2))
        .page(1, plan(ARCHITECT).name("Section"))
        .page(2, plan(half).name("Frame").background())
        .page(3, plan(NONE).name("Notes"))
        .build();
    let (xml, _) = save(&doc);
    let pages: Vec<&str> = xml.split("</diagram>").filter(|page| page.contains("<diagram ")).collect();
    assert_eq!(pages.len(), 4);
    for (page, scale) in pages.iter().zip([PLAN, ARCHITECT, half, NONE]) {
        assert_scaled(page, scale.3, &format!("the page of {}", scale.3));
    }
    // A page with no scale is written as a drawing of that page alone.
    let alone = save(&DocBuilder::new().page(3, plan(NONE).name("Notes")).build()).0;
    let model = |xml: &str| xml[xml.rfind("<diagram ").expect("a page")..].to_owned();
    assert_eq!(model(&xml), model(&alone));
}

#[test]
fn a_page_whose_scale_the_file_does_not_hold_writes_no_size_times_it() {
    // 1 inch to 100 feet: 1,200, past the 1,000 the file holds, so the page is written with none.
    let (xml, saved) = save(&one_page(plan((1.0, 1_200.0, "FT", 1_200.0))));
    assert!(xml.contains("pageScale=\"1\""), "{xml}");
    assert_eq!(saved.written.notes.iter().filter(|note| note.class == "drawio_write_scale_dropped").count(), 1);
    assert_scaled(&xml, 1.0, "with no scale");
}

/// Every number that the key `key` has in `xml`, in the order of the cells.
fn all_px(xml: &str, key: &str) -> Vec<f64> {
    xml.split(&format!(";{key}=")).skip(1).filter_map(|rest| rest.split(';').next()?.parse().ok()).collect()
}

#[test]
fn a_scaled_plan_that_came_through_a_vsdx_or_an_odg_file_is_written_the_same() {
    for scale in [PLAN, ARCHITECT] {
        let k = scale.3;
        let dir = Dir::new();
        // DiaCraft makes the file: the plan as a drawing of the session, saved as the type.
        dir.write("plan.drawio", save(&one_page(plan(scale))).0.as_bytes());
        for name in ["plan.vsdx", "plan.odg"] {
            let mut s = opened(&dir.path("plan.drawio"));
            run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
            let mut s = opened(&dir.path(name));
            let out = dir.path(&format!("{name}.drawio"));
            run(&mut s, "file.save_as", json!({ "path": out }));
            let xml = String::from_utf8(dir.read(&format!("{name}.drawio"))).expect("a file in UTF-8");
            let holds = |key: &str, points: &[f64]| {
                let got = all_px(&xml, key);
                for want in points.iter().map(|points| points * POINT * 100.0 * k) {
                    assert!(got.iter().any(|got| (got - want).abs() <= want * 0.01), "{name} at {k}: no {key} of {want} in {got:?}");
                }
            };
            holds("fontSize", &[10.0]);
            holds("strokeWidth", &[0.5, 1.0, 0.75]);
            holds("spacingLeft", &[4.0]);
            let run = 14.0 * POINT * 100.0 * k;
            assert!((run_px(&xml) - run).abs() <= run * 0.01, "{name} at {k}: a run of {run} is {}", run_px(&xml));
        }
    }
}

#[test]
fn a_copy_as_a_diagram_keeps_the_proportion_and_pastes_back_as_large_as_it_was() {
    let copied = |scale: Scale| copy_diagram(&one_page(plan(scale)), 1, &[1, 2, 3, 4]).expect("a copy").xml;
    // The cells of a copy are numbered from 2.
    let sizes = |xml: &str, k: f64| {
        for (key, id, on_paper) in SIZES {
            let id = id.strip_prefix('s').and_then(|n| n.parse::<u32>().ok()).expect("an id") + 1;
            let got = px(xml, &id.to_string(), key);
            assert!((got - on_paper * k).abs() <= rounding(k), "a copy at {k}: {key} of {id} is {got}, and {on_paper} on paper");
        }
    };
    let plain = copied(NONE);
    assert!(plain.starts_with("<mxGraphModel><root>"), "a copy of a page with no scale says none: {plain}");
    sizes(&plain, 1.0);
    let scaled = copied(PLAN);
    sizes(&scaled, 50.0);
    assert!(scaled.starts_with("<mxGraphModel pageScale=\"50\" diacraftScaled=\"1\"><root>"), "the copy says what its px are: {scaled}");

    // Pasted on a page of the same scale: the shapes and their words as they were.
    let mut s = pinned();
    run(&mut s, "page.scale", json!({ "preset": "metric_1_50" }));
    let page = s.document().and_then(Document::first_foreground_page).expect("a page").id;
    let made = paste(&mut s, &shapes_of(Kind::Text, scaled.as_bytes()), json!({}));
    assert_eq!(made.len(), 4);
    let (source, pasted) = (one_page(plan(PLAN)), s.document().expect("a drawing"));
    for (id, addr) in on_paper() {
        let at = made[usize::try_from(id - 1).expect("a small id")];
        let (got, want) = (number(pasted, page, at, &addr), number(&source, 1, id, &addr));
        assert!((got - want).abs() <= 1.1e-6, "pasted: {addr:?} of {id} is {got} and was {want}");
    }
}

#[test]
fn a_file_of_ours_at_any_drawing_scale_that_is_opened_and_saved_keeps_its_px() {
    for k in [1.0, 2.0, 0.5, 50.0] {
        let style = format!("rounded=0;whiteSpace=wrap;fontSize={};strokeWidth={};spacing={};", 12.0 * k, 2.0 * k, 10.0 * k);
        let edge = format!("edgeStyle=none;rounded=0;endArrow=block;endSize={};strokeWidth={};fontSize={};", 8.0 * k, k, 11.0 * k);
        let border = "edgeLabel;labelBorderColor=#ff0000;labelBackgroundColor=#ffffff;";
        let cells = format!(
            "{ROOT_CELLS}<mxCell id=\"a\" value=\"Room\" style=\"{style}\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"{0}\" y=\"{0}\" width=\"{1}\" height=\"{0}\" as=\"geometry\"/></mxCell>\
             <mxCell id=\"e\" value=\"\" style=\"{edge}\" edge=\"1\" parent=\"1\"><mxGeometry relative=\"1\" as=\"geometry\"><mxPoint x=\"{0}\" y=\"{1}\" as=\"sourcePoint\"/><mxPoint x=\"{2}\" y=\"{1}\" as=\"targetPoint\"/></mxGeometry></mxCell>\
             <mxCell id=\"w\" value=\"way\" style=\"edgeLabel;\" vertex=\"1\" connectable=\"0\" parent=\"e\"><mxGeometry relative=\"1\" as=\"geometry\"/></mxCell>\
             <mxCell id=\"b\" value=\"framed\" style=\"{border}\" vertex=\"1\" connectable=\"0\" parent=\"e\"><mxGeometry x=\"0.5\" relative=\"1\" as=\"geometry\"/></mxCell>",
            60.0 * k,
            120.0 * k,
            500.0 * k,
        );
        let page = format!(
            "<diagram id=\"p\" name=\"Page-1\" diacraftScaled=\"1\"><mxGraphModel page=\"1\" pageScale=\"{k}\" pageWidth=\"850\" pageHeight=\"1100\"><root>{cells}</root></mxGraphModel></diagram>"
        );
        let (xml, saved) = save(&reopen(&mxfile(&[page])));
        assert!(xml.contains(&format!("pageScale=\"{k}\" pageWidth=\"850\" pageHeight=\"1100\"")), "{xml}");
        let want =
            [("s1", "fontSize", 12.0), ("s1", "strokeWidth", 2.0), ("s1", "spacingLeft", 10.0), ("s2", "strokeWidth", 1.0), ("s2", "endSize", 8.0)];
        for (id, key, on_paper) in want {
            let got = px(&xml, id, key);
            assert!((got - on_paper * k).abs() <= rounding(k), "at page scale {k}: {key} of {id} is {got}, and {on_paper} times it in the file");
        }
        // The border round a label is draw.io's line of 1 px at any scale, so it comes back as one and nothing of it is counted.
        assert!(xml.contains("labelBorderColor=#FF0000"), "{xml}");
        let lost: Vec<&str> = saved.written.notes.iter().map(|note| &*note.class).filter(|class| *class == "drawio_write_effect_dropped").collect();
        assert!(lost.is_empty(), "at page scale {k}: {:?}", saved.written.notes);
    }
}
