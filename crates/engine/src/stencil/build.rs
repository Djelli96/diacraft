//! What every finisher of a built-in master shares.

mod cells;

pub(in crate::stencil) use cells::{put, put_row_cell};
#[cfg(feature = "stencil-tables")]
pub(in crate::stencil) use cells::{put_cell, put_shape_cell};
