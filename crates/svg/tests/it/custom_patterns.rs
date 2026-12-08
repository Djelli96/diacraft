//! Custom fill and line patterns in an SVG file: the tiles are vector paths through the same walk as the window, inside a clip path of the fill, and no
//! picture; past the cap the fill is the foreground and the export lists the skip. The pages are 4 by 4 inches at 96 pixels to the inch.

use std::sync::Arc;

use diacraft_doc::Document;
use diacraft_render::SkipKind;
use diacraft_svg::SvgOptions;
use diacraft_testkit::build::{MasterBuilder, ShapeBuilder};

use crate::support::*;

/// A document whose page holds a 2 by 2 inch rectangle at (1, 1) filled with `USE("Gx1")` over a red foreground, and the tile `Gx1` (`page` inches square, a blue square of `side` in its
/// middle) with `flags`.
fn patterned(page_side: f64, side: f64, flags: u32) -> Document {
    let at = (page_side - side) / 2.0;
    let tile = MasterBuilder::new()
        .name("Gx1")
        .cell("PageWidth", &page_side.to_string())
        .cell("PageHeight", &page_side.to_string())
        .cell("PageScale", "1")
        .cell("DrawingScale", "1")
        .shape(rect(5, at, at, side, side).cell("FillPattern", "1").cell("FillForegnd", "#0000FF").cell("LinePattern", "0"));
    let shape: ShapeBuilder =
        rect(1, 1.0, 1.0, 2.0, 2.0).formula("FillPattern", "USE(\"Gx1\")", "254").cell("FillForegnd", "#FF0000").cell("LinePattern", "0");
    let mut doc = base().master(1, tile).page(1, page(4.0, 4.0).shape(shape)).build();
    if let Some(master) = doc.masters.get_mut(0) {
        Arc::make_mut(master).pattern_flags = Some(flags);
    }
    doc
}

#[test]
fn a_repeated_tile_is_paths_inside_a_clip_of_the_fill_and_no_picture() {
    let (out, root) = export(&patterned(0.5, 0.2, 4), &SvgOptions::default());
    assert_eq!(out.count(SkipKind::CustomPattern), 0, "{:?}", out.skipped);
    assert!(named(&root, "image").is_empty(), "no raster tile");
    let blue: Vec<&diacraft_opc::xml::El> = named(&root, "path").into_iter().filter(|p| p.attr("fill") == Some("#0000ff")).collect();
    // Four by four tiles cover the fill (and their neighbours may be written, cut away by the clip).
    assert!(blue.len() >= 16, "{} copies", blue.len());
    let clips = named(&root, "clipPath");
    assert!(!clips.is_empty(), "the copies are clipped to the fill");
    // The first copy's square: (1.15, 1.15) to (1.35, 1.35) inches is pixels 110.4 to 129.6 across and 254.4 to 273.6 down.
    assert!(
        blue.iter().any(|p| {
            let (x0, y0, x1, y1) = bbox(attr(p, "d"));
            close(x0, 110.4) && close(x1, 129.6) && close(y0, 254.4) && close(y1, 273.6)
        }),
        "a copy at the shape's corner"
    );
    assert!(named(&root, "path").iter().all(|p| p.attr("fill") != Some("#ff0000")), "the foreground is not painted");
}

#[test]
fn past_the_cap_the_fill_is_its_foreground_and_the_skip_is_listed() {
    let (out, root) = export(&patterned(0.001, 0.0004, 4), &SvgOptions::default());
    assert_eq!(out.count(SkipKind::CustomPattern), 1, "{:?}", out.skipped);
    assert!(named(&root, "path").iter().any(|p| p.attr("fill") == Some("#ff0000")));
    assert!(named(&root, "path").iter().all(|p| p.attr("fill") != Some("#0000ff")));
}
