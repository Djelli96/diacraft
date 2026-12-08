//! Custom fill patterns in a PDF file: the tiles are vector paths inside a clip of the fill, and no picture. The pages are 4 by 4 inches at 72 points
//! to the inch, so paper inch `(x, y)` is point `(72 x, 288 - 72 y)`.

use std::sync::Arc;

use diacraft_render::SkipKind;
use diacraft_testkit::build::MasterBuilder;

use crate::support::*;

fn patterned(flags: u32) -> diacraft_doc::Document {
    let tile = MasterBuilder::new()
        .name("Gx1")
        .cell("PageWidth", "0.5")
        .cell("PageHeight", "0.5")
        .cell("PageScale", "1")
        .cell("DrawingScale", "1")
        .shape(rect(5, 0.15, 0.15, 0.2, 0.2).cell("FillPattern", "1").cell("FillForegnd", "#0000FF").cell("LinePattern", "0"));
    let shape = rect(1, 1.0, 1.0, 2.0, 2.0).formula("FillPattern", "USE(\"Gx1\")", "254").cell("FillForegnd", "#FF0000").cell("LinePattern", "0");
    let mut doc = base().master(1, tile).page(1, page(4.0, 4.0).shape(shape)).build();
    if let Some(master) = doc.masters.get_mut(0) {
        Arc::make_mut(master).pattern_flags = Some(flags);
    }
    doc
}

#[test]
fn a_repeated_tile_is_vector_paths_clipped_to_the_fill_and_a_centred_one_is_one_path() {
    let (out, seen) = export(&patterned(4), &plain());
    assert_eq!(out.count(SkipKind::CustomPattern), 0, "{:?}", out.skipped);
    assert!(seen.images.is_empty(), "no raster tile");
    let blue = seen.with_colour([0, 0, 255]);
    assert!(blue.len() >= 16, "{} copies", blue.len());
    assert!(!seen.clips.is_empty(), "clipped to the fill");
    // The first copy: (1.15, 1.15) to (1.35, 1.35) inches, points 82.8 to 97.2 across and 190.8 to 205.2 down.
    assert!(blue.iter().any(|p| close(p.bbox.x0, 82.8) && close(p.bbox.x1, 97.2) && close(p.bbox.y0, 190.8) && close(p.bbox.y1, 205.2)));
    assert!(seen.with_colour([255, 0, 0]).is_empty(), "the foreground is not painted");
    let (_, centred) = export(&patterned(4100), &plain());
    let one = centred.with_colour([0, 0, 255]);
    assert_eq!(one.len(), 1);
    // The centre of the fill is (2, 2): the square from 1.9 to 2.1 inches, points 136.8 to 151.2.
    assert!(close(one[0].bbox.x0, 136.8) && close(one[0].bbox.x1, 151.2), "{:?}", one[0].bbox);
}
