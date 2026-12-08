//! The picture of a tile of the callout gallery (ours).
//!
//! The gallery's tiles show the shapes themselves, as the specifications say ("14 tiles ... each shows the word Text"). A tile is **the callout the command makes, drawn by the renderer**:
//! the callout of the style is added to a drawing of its own (a blank one, a page of 2.4 by 1.4 inches, nothing tied, the end of the leader at its default place), the page is recalculated, and the page is drawn
//! on white paper. So a tile can never show a figure the command does not make, and a tile that fails to draw is a bug in a tile's geometry that a test finds. The drawing is thrown away; the session's
//! document is not touched.

use diacraft_doc::Document;
use diacraft_render::export::unpremultiply;
use diacraft_render::{Renderer, View};

use super::callouts::add_callouts;
use super::page_setup::{SizeChoice, set_size};
use super::{Problem, settle};
use crate::stencil::CalloutStyle;

/// The size of the page a basic tile is drawn from, in inches.
pub const PREVIEW_PAGE: (f64, f64) = (2.4, 1.4);

/// The size of the page a decorative design's tile is drawn from, in inches: its box, 160 by 90 pixels, with a little room round it. A whole number of pixels to each side when the width is a multiple
/// of 5 pixels.
pub const DESIGN_PAGE: (f64, f64) = (1.8, 1.08);

/// The size of the page the tile `style` is drawn from, in inches: [`PREVIEW_PAGE`] for a basic one and [`DESIGN_PAGE`] for a decorative design.
pub fn preview_page(style: &CalloutStyle) -> (f64, f64) {
    if style.collection() == "basic" { PREVIEW_PAGE } else { DESIGN_PAGE }
}

/// The pixels to a paper inch a picture may be drawn at (a whole number of pixels to each side of the page when it is a multiple of 5: 50 gives 120 by 70).
pub const PREVIEW_PPI: std::ops::RangeInclusive<f64> = 8.0..=240.0;

/// A tile's picture: `width` by `height` pixels of straight (not premultiplied) RGBA, row by row from the top, on white.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Preview {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

fn problem(p: Problem) -> String {
    p.message
}

/// The picture of the tile `style` at `ppi` pixels to an inch. An error in words when the tile cannot be drawn.
pub fn preview(style: &CalloutStyle, ppi: f64) -> Result<Preview, String> {
    if !(ppi.is_finite() && PREVIEW_PPI.contains(&ppi)) {
        return Err(format!("a tile is drawn at {} to {} pixels to the inch", PREVIEW_PPI.start(), PREVIEW_PPI.end()));
    }
    let mut doc = Document::new_blank();
    let page = doc.pages.iter().next().map(|p| p.id).ok_or("the blank drawing has no page")?;
    let (page_w, page_h) = preview_page(style);
    set_size(&mut doc, page, SizeChoice::Custom { width: page_w, height: page_h }).map_err(problem)?;
    let before = doc.clone();
    // A basic callout's box is placed so that the end of its leader, which is below and to the left of it, is on the page; a design is drawn in its box, in the middle.
    let (x, y) = if style.collection() == "basic" { (1.3, 0.95) } else { (page_w * 0.5, page_h * 0.5) };
    let k = super::units_per_inch(&doc, page);
    add_callouts(&mut doc, page, style, &[], Some((x * k, y * k)), crate::stencil::CALLOUT_TEXT, 0).map_err(problem)?;
    settle(&mut doc, &before, page, &[1], &[]).map_err(problem)?;
    let view = View::fit_page(&doc, page, ppi).ok_or("the page cannot be drawn at that size")?;
    let mut renderer = Renderer::with_shared_fonts(crate::measure::renderer_fonts());
    renderer.set_paper(Some(diacraft_color::Rgba::WHITE));
    let rendered = renderer.render(&doc, page, &view);
    if rendered.rgba_premul.is_empty() {
        return Err("the tile could not be drawn".to_owned());
    }
    Ok(Preview { width: rendered.width, height: rendered.height, rgba: unpremultiply(&rendered.rgba_premul) })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;
    use crate::stencil::{CALLOUT_STYLES, CalloutStyle};

    /// How many pixels are not white.
    fn inked(p: &Preview) -> usize {
        p.rgba.as_chunks::<4>().0.iter().filter(|px| px[..3].iter().any(|c| *c < 200)).count()
    }

    #[test]
    fn every_tile_draws_ink_on_white_and_no_two_tiles_are_the_same_picture() {
        let styles: Vec<&CalloutStyle> = CalloutStyle::all().collect();
        let pictures: Vec<Preview> = styles.iter().map(|s| preview(s, 50.0).unwrap_or_else(|e| panic!("{}: {e}", s.id))).collect();
        for (style, picture) in styles.iter().zip(&pictures) {
            let want = if style.collection() == "basic" { (120, 70) } else { (90, 54) };
            assert_eq!((picture.width, picture.height), want, "{}", style.id);
            assert_eq!(picture.rgba.len(), (picture.width * picture.height * 4) as usize);
            assert!(inked(picture) > 30, "{}: the tile shows something: {} pixels are ink", style.id, inked(picture));
            assert!(picture.rgba.as_chunks::<4>().0.iter().all(|px| px[3] == 255), "{}: the paper is opaque", style.id);
            // The corners are paper.
            assert_eq!(&picture.rgba[..4], &[255, 255, 255, 255], "{}", style.id);
        }
        for (i, a) in pictures.iter().enumerate() {
            for (j, b) in pictures.iter().enumerate().skip(i + 1) {
                assert_ne!(a.rgba, b.rgba, "{} and {} are drawn alike", styles[i].id, styles[j].id);
            }
        }
    }

    /// To look at the tiles: `CALLOUT_SHEET=/absolute/sheet.png cargo test -p diacraft-engine --lib -- --ignored a_contact_sheet`. Writes the tiles in rows of four, two pixels apart, the basic ones at 50
    /// pixels to the inch and the designs at 120.
    #[test]
    #[ignore = "writes a picture to the path in CALLOUT_SHEET"]
    fn a_contact_sheet_of_the_tiles_is_written_where_the_environment_says() {
        let Some(path) = std::env::var_os("CALLOUT_SHEET") else { return };
        let tiles: Vec<Preview> = CalloutStyle::all().map(|s| preview(s, if s.collection() == "basic" { 50.0 } else { 120.0 }).unwrap()).collect();
        let w = tiles.iter().map(|t| t.width as usize).max().unwrap_or(1);
        let h = tiles.iter().map(|t| t.height as usize).max().unwrap_or(1);
        let (gap, per_row) = (2_usize, 4_usize);
        let rows = tiles.len().div_ceil(per_row);
        let (sheet_w, sheet_h) = (per_row * (w + gap), rows * (h + gap));
        let mut rgba = vec![160_u8; sheet_w * sheet_h * 4];
        for (n, tile) in tiles.iter().enumerate() {
            let (x0, y0) = ((n % per_row) * (w + gap), (n / per_row) * (h + gap));
            let (tw, th) = (tile.width as usize, tile.height as usize);
            for y in 0..th {
                let from = y * tw * 4;
                let to = ((y0 + y) * sheet_w + x0) * 4;
                rgba[to..to + tw * 4].copy_from_slice(&tile.rgba[from..from + tw * 4]);
            }
        }
        let png = diacraft_render::export::encode_png(sheet_w as u32, sheet_h as u32, &rgba, None).unwrap();
        std::fs::write(path, png).unwrap();
    }

    #[test]
    fn a_size_that_is_not_a_number_or_is_out_of_range_is_refused_in_words() {
        for bad in [f64::NAN, f64::INFINITY, 0.0, -3.0, 7.9, 240.1, 1.0e9] {
            let e = preview(&CALLOUT_STYLES[0], bad).unwrap_err();
            assert!(e.contains("pixels to the inch"), "{bad}: {e}");
        }
    }
}
