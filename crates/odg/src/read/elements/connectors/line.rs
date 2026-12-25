//! The connector's own line: its frame, from its begin and end on the page (inches, y up; the begin is the frame's origin and the x axis runs to the end), and the
//! flag of the route drawn in it, which takes no fill.

use std::sync::Arc;

use diacraft_doc::{CellName, Sheet};

use crate::error::OdgError;
use crate::read::values::cells;
use crate::read::{Reader, cost};

/// The connector's own frame: its begin and end on the page (inches, y up), and the frame they make (the
/// begin is the frame's origin and the x axis runs to the end).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Line {
    pub begin: (f64, f64),
    pub end: (f64, f64),
    pub unit: Option<&'static str>,
}

impl Line {
    pub(super) fn angle(&self) -> f64 {
        let a = (self.end.1 - self.begin.1).atan2(self.end.0 - self.begin.0);
        if a.is_finite() { a } else { 0.0 }
    }

    /// A point of the page (inches, y up) in the frame.
    pub(super) fn to_frame(self, p: (f64, f64)) -> (f64, f64) {
        let (s, c) = self.angle().sin_cos();
        let (dx, dy) = (p.0 - self.begin.0, p.1 - self.begin.1);
        (dx * c + dy * s, -dx * s + dy * c)
    }
}

/// Gives the section of the route just put on `sheet` `NoFill` 1: LibreOffice draws no fill on a connector, whatever its style says, and the route is an open
/// path, which a fill would paint closed by its chord. The shape's fill cells stay as read: the inside of a hollow line end takes them, and a save writes them back.
pub(crate) fn no_fill(r: &mut Reader, sheet: &mut Sheet) -> Result<(), OdgError> {
    r.take_items(cost::SECTION_CELLS)?;
    if let Some(section) = sheet.sections.last_mut() {
        Arc::make_mut(section).put_cell(&CellName::new("NoFill"), cells::plain(1.0)).map_err(OdgError::Model)?;
    }
    Ok(())
}
