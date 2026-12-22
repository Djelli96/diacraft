//! The drawing core: what the editing commands do to a document, in the page's drawing units.
//!

use diacraft_doc::{CellAddr, CellEdit, CellWrite, DocError, Document, Owner, Shape, ShapeRef, SheetRef, WriteOrigin, WriteOutcome};

use crate::error::EngineError;
pub(crate) use arrange::SAME_PLACE;
pub(crate) use arrange::angle_text;
pub(crate) use connectors::frame_cells as line_frame_cells;
pub(crate) use connectors::glue_place;
pub(crate) use external::{external_centre, insert as insert_external};
pub(crate) use fit_drawing::drawn_extent;
pub(crate) use fit_drawing::{fit_around, plan_around};
pub(crate) use forget::{Leaving, forget_members, take_out_found};
pub(crate) use glue::{AT_POINT, place_moved_ends};
pub(crate) use group::is_memberless_group;
pub(crate) use label::{Anchored as LabelAnchor, LABEL_BACKGROUND, UPRIGHT};
pub(crate) use label_line::{TurnedLabel, lay_along};
pub(crate) use landing::route_landed;

/// The farthest a coordinate or a size may be from the page's origin, in drawing units: past any page, short of overflowing arithmetic.
pub const MAX_COORD: f64 = 1.0e6;

/// The most characters of text one shape holds through `shape.set_text`.
pub const MAX_TEXT_CHARS: usize = 100_000;

/// Why an edit could not be made. Whatever the reason, the document is as it was (the caller edits a copy).
pub struct Problem {
    /// Whether the fault is in what the caller asked (bad parameters), and not in the document's state.
    pub bad_params: bool,
    pub message: String,
    /// The built-in stencil whose master could not be had, which makes the error the one with the code `stencil_unavailable`.
    pub stencil_unavailable: Option<&'static str>,
    /// The built-in stencil whose file has not come yet, which makes the error the one with the code `not_loaded`.
    pub not_loaded: Option<&'static str>,
}

impl Problem {
    pub(crate) fn bad(message: impl Into<String>) -> Problem {
    }

    pub(crate) fn failed(message: impl Into<String>) -> Problem {
    }

    /// The error a command `cmd` reports for it.
    pub fn into_engine(self, cmd: &str) -> EngineError {
        if let Some(stencil) = self.not_loaded {
            return crate::error::not_loaded(cmd, stencil, self.message);
        }
        match self.stencil_unavailable {
            Some(stencil) => crate::error::stencil_unavailable(cmd, stencil, self.message),
            None if self.bad_params => crate::error::bad(cmd, self.message),
    }
}

impl From<DocError> for Problem {
    fn from(error: DocError) -> Problem {
        Problem::failed(error.to_string())
    }
}

/// A coordinate or size that is a number and within [`MAX_COORD`].
pub(crate) fn checked(name: &str, value: f64) -> Result<f64, Problem> {
    if value.is_finite() && value.abs() <= MAX_COORD {
        Ok(value)
    } else {
        Err(Problem::bad(format!("`{name}` must be a number within {MAX_COORD} of the page's origin")))
    }
}

/// The page, which must be there.
pub(crate) fn require_page(doc: &Document, page: u32) -> Result<(), Problem> {
    doc.page(page).map(|_| ()).ok_or_else(|| Problem::bad(format!("there is no page {page}")))
}

/// The path of the shape `id` on a page, which must be there.
pub(crate) fn require_shape(doc: &Document, page: u32, id: u32) -> Result<ShapeRef, Problem> {
    require_page(doc, page)?;
    doc.find_shape(Owner::Page(page), id).ok_or_else(|| Problem::bad(format!("page {page} has no shape {id}")))
}

/// [`require_shape`] asked of the session's index of the page ([`page_index`]), which reads the chunks an edit replaced and not the whole list: for the shape a command has just made.
pub(crate) fn require_shape_indexed(doc: &Document, page: u32, id: u32) -> Result<ShapeRef, Problem> {
    require_page(doc, page)?;
    page_index::find_shape(doc, page, id).ok_or_else(|| Problem::bad(format!("page {page} has no shape {id}")))
}

/// The shape with this `ID` on a page, or why there is none: for the commands that ask the engine about a shape before they edit it.
    require_shape(doc, page, id)
}

/// The page, to change.
pub(crate) fn page_mut(doc: &mut Document, page: u32) -> Option<&mut diacraft_doc::Page> {
    let at = doc.pages.iter().position(|p| p.id == page)?;
    doc.pages.get_mut(at).map(Arc::make_mut)
}

/// The shape at `path` on a page, to change: every `Arc` on the way is made unique first, so older copies of the document keep what they had.
pub(crate) fn shape_mut<'a>(doc: &'a mut Document, page: u32, path: &[u32]) -> Option<&'a mut Shape> {
    let at = doc.pages.iter().position(|p| p.id == page)?;
    let page = Arc::make_mut(doc.pages.get_mut(at)?);
    let (first, rest) = path.split_first()?;
    let mut shape = Arc::make_mut(page.shapes.get_mut(usize::try_from(*first).ok()?)?);
    for step in rest {
        shape = Arc::make_mut(shape.children.get_mut(usize::try_from(*step).ok()?)?);
    }
    Some(shape)
}

/// Writes cells as a drag in the window does (`WriteOrigin::Drawing`): all or nothing, and a cell a `GUARD` protects is an error and not a
/// silent skip (reports it to the caller).
pub(crate) fn write_cells(doc: &mut Document, writes: Vec<(SheetRef, CellAddr, CellEdit)>) -> Result<(), Problem> {
    let batch = writes.into_iter().map(|(sheet, addr, edit)| (sheet, CellWrite { addr, edit, origin: WriteOrigin::Drawing })).collect();
    let outcomes = doc.write_batch(batch)?;
    if outcomes.contains(&WriteOutcome::KeptGuarded) {
        return Err(Problem::failed("a cell of the shape is protected by GUARD and cannot be changed by a drag"));
    }
    Ok(())
}

/// Sets a length cell directly under `sheet`, the way a drag does: a cell whose formula is `BOUND(...)` or `SETATREF(...)` keeps it and
/// passes the number on, any other becomes a value of its own. A guarded cell is an error.
pub(crate) fn write_length(doc: &mut Document, sheet: &SheetRef, name: &str, value: f64) -> Result<(), Problem> {
    write_quantity(doc, sheet, name, &diacraft_units::Quantity::new(value, diacraft_units::Unit::Inch))
}

/// [`write_length`] for any quantity (an angle in radians, a flip's 0 or 1).
pub(crate) fn write_quantity(doc: &mut Document, sheet: &SheetRef, name: &str, quantity: &diacraft_units::Quantity) -> Result<(), Problem> {
    match diacraft_calc::write_value(doc, sheet, &CellAddr::direct(name), quantity, WriteOrigin::Drawing)? {
        WriteOutcome::Written => Ok(()),
        WriteOutcome::KeptGuarded | WriteOutcome::Skipped => {
            Err(Problem::failed(format!("`{name}` is protected by GUARD and cannot be changed by a drag")))
        }
    }
}
