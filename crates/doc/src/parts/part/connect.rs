//! One `Connect` element of a page or master part.

use crate::parts::package::{Ext, Kept};
use crate::sheet::raw::RawAttrs;
use std::sync::Arc;

/// A `Connect` element: one connection between two shapes. MS-VSDX calls them unused; the sample files
/// routing oracle reads them, and DiaCraft keeps them in step with what a connector's cells say.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Connect {
    pub from_sheet: u32,
    pub from_cell: Option<Arc<str>>,
    pub from_part: Option<u32>,
    pub to_sheet: u32,
    pub to_cell: Option<Arc<str>>,
    pub to_part: Option<u32>,
    pub raw: RawAttrs,
    /// What the element holds that no field reads, tagged by format; see [`crate::package`].
    pub ext: Ext<Kept>,
    /// A record DiaCraft worked out on open from a glue formula that no element of the file records ( [`crate::formula_glue`]).
    /// Everything that reads connections reads it as it reads the file's, and **no writer stores it**: see
    /// [`super::Connects::written`]. An edit that glues the end again makes a record of its own in its place.
    pub derived: bool,
}

impl Connect {
    /// Whether the connection starts at an end of its sheet: its `FromCell` is a cell of the begin or of the end.
    pub fn is_an_end(&self) -> bool {
        matches!(self.from_cell.as_deref(), Some("BeginX" | "BeginY" | "EndX" | "EndY"))
    }
}
