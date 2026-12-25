//! A page's size, scale and background (M-OUT-PAGE), and which page is the colour page a draw.io `background` made (backwards).

use diacraft_doc::{CellAddr, Owner, Page, ShapeRef, ShapeType, SheetRef};
use diacraft_geom::kurbo::Size;
use diacraft_mxfile::write::share;
use diacraft_mxfile::{PRINT_SCALE_ROW, PaperScale};

use super::outline;
use super::shape::{paint, user_text};
use crate::draw::read::Reader;

/// The name of the page a draw.io file's page colour became.
const COLOUR_PAGE: &str = "Background colour";

/// Positions and sizes within this, in inches, are the same.
const NEAR: f64 = 0.01;

/// A page's size in drawing units and its scale.
#[derive(Clone, Copy, Debug)]
pub(super) struct Sheet {
    pub width: f64,
    pub height: f64,
    /// `DrawingScale` over `PageScale`, within 0.001 to 1,000.
    pub scale: f64,
    /// Whether the page's own scale could not be used, and 1 is written.
    pub scale_lost: bool,
    /// What a size on paper is in the px of the written page.
    pub paper: PaperScale,
    /// The sizes on paper are written times `scale`: a drawing scale, and not draw.io's print scale.
    pub scaled: bool,
}

/// The size and scale of page `page`.
pub(super) fn sheet(reader: &Reader<'_>, page: u32) -> Sheet {
    let at = SheetRef::Page(page);
    let cell = |name: &str, absent: f64| {
        if reader.is_set(&at, &CellAddr::direct(name)) { reader.number(&at, name) } else { absent }
    };
    let positive = |n: f64, absent: f64| if n.is_finite() && n > 0.0 { n } else { absent };
    let width = positive(cell("PageWidth", 8.5), 8.5);
    let height = positive(cell("PageHeight", 11.0), 11.0);
    let (drawing, paper) = (cell("DrawingScale", 1.0), cell("PageScale", 1.0));
    let scale = drawing / paper;
    let kept = scale.is_finite() && (0.001..=1000.0).contains(&scale) && drawing > 0.0 && paper > 0.0;
    let scale = if kept { scale } else { 1.0 };
    // A `.drawio` file's own scale is a print scale for as long as it is the page's (the reader's row): nothing is written times it.
    let written = share(scale);
    let scaled = written != "1" && user_text(reader, &at, PRINT_SCALE_ROW).is_none_or(|held| held != written);
    let paper = if scaled { PaperScale::as_written(scale) } else { PaperScale::default() };
    Sheet { width, height, scale, scale_lost: !kept, paper, scaled }
}

/// The colour of `page` when it is exactly what the import makes of a page colour: a background page called "Background colour" that holds one rectangle with no text, the size of the
/// page and centred on it, filled and not see-through, with no line, and not to be selected. Such a page is not written; each page that names it gets its colour.
pub(super) fn colour_page(reader: &Reader<'_>, page: &Page, rows: &outline::RowBudget) -> Option<String> {
    if &*page.name == COLOUR_PAGE { page_colour(reader, page, rows) } else { None }
}

/// [`colour_page`] of a background page of any name: the colour of one that shows nothing but its colour.
pub(super) fn page_colour(reader: &Reader<'_>, page: &Page, rows: &outline::RowBudget) -> Option<String> {
    if !page.background || page.shapes.len() != 1 {
        return None;
    }
    let shape = page.shapes.iter().next()?;
    if shape.del || shape.kind == ShapeType::Group || !shape.children.is_empty() {
        return None;
    }
    let at = ShapeRef { owner: Owner::Page(page.id), path: vec![0] };
    let sheet_of_shape = SheetRef::Shape(at.clone());
    let n = |name: &str| reader.number(&sheet_of_shape, name);
    if reader.is_one_d(&sheet_of_shape)
        || n("FillPattern") != 1.0
        // A see-through fill is not a page's colour, which is solid.
        || n("FillForegndTrans") != 0.0
        || n("LinePattern") != 0.0
        || n("LockSelect") != 1.0
        || n("FillGradientEnabled") != 0.0
        || n("Angle") != 0.0
        || !crate::draw::shown_parts_with(reader.resolver(), &at).iter().all(|p| match p {
            diacraft_doc::TextPart::Chars(c) => c.is_empty(),
            diacraft_doc::TextPart::Fld { .. } => false,
            _ => true,
        })
    {
        return None;
    }
    let size = sheet(reader, page.id);
    let (w, h) = (n("Width"), n("Height"));
    let centre = reader.to_page(&at, (w / 2.0, h / 2.0));
    let near = |a: f64, b: f64| (a - b).abs() <= NEAR;
    if !(near(w, size.width) && near(h, size.height) && near(centre.0, size.width / 2.0) && near(centre.1, size.height / 2.0)) {
        return None;
    }
    let (sections, cut) = outline::shown(reader, &sheet_of_shape, rows);
    let [section] = sections.as_slice() else { return None };
    let box_size = Size::new(w, h);
    let steps = outline::walk(&section.rows, box_size)?;
    let keys = outline::named(section, &steps, box_size, n("Rounding"))?;
    if cut || section.no_fill || keys != [("rounded", "0".to_owned())] {
        return None;
    }
    paint(reader, &sheet_of_shape, "FillForegnd")
}
