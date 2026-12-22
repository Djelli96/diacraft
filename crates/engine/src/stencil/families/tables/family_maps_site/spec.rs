//! How a master of the site and map stencils is written down for the finisher: the fields of its spec that the generic build does not act on (the text block, alignment and margins of
//! M6, the handles of M8, the hidden Shape Data rows of M10) and the cells its own rules write (road widths, parking sizes, colours, menu ticks), and the look of a one-dimensional
//! master.

use crate::stencil::{ConnectorLook, FieldDef, LineEnd, Route};

/// One control handle (M8): its row, its place (shares of the box; `y` in inches on the master's paper where the spec gives inches), its behaviour codes, whether it glues,
/// and its tip.
#[derive(Clone, Copy, Debug)]
pub(super) struct Handle {
    pub row: &'static str,
    pub x: f64,
    pub y: f64,
    pub y_inches: bool,
    pub xcon: u8,
    pub ycon: u8,
    pub glue: bool,
    pub tip: &'static str,
}

/// A cell the finisher writes as a formula: a cell of the shape's own (`section` empty), or a cell of the row `row` of the section `section` (`Property`, `Actions`, `Control`, `User`).
/// The build settles it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Write {
    pub section: &'static str,
    pub row: &'static str,
    pub cell: &'static str,
    pub formula: &'static str,
}

/// The finisher's facts of one master.
#[derive(Clone, Copy, Debug)]
pub(super) struct Extra {
    pub identity: (u16, u16),
    /// `HorzAlign` and `VerticalAlign` (M6).
    pub align: (u8, u8),
    /// Left, right, top and bottom margins in points (M6).
    pub margins: [f64; 4],
    /// The text block (M6): its pin's place and its width and height, as shares of the box.
    pub block: Option<[f64; 4]>,
    pub handles: &'static [Handle],
    /// The Shape Data rows the shape keeps hidden (M10).
    pub hidden_data: &'static [&'static str],
    /// The cells the stencils' own rules write, after everything else.
    pub writes: &'static [Write],
    /// The Shape Data rows a drop puts on the page when it has none of that name: a road's base width.
    pub page: &'static [FieldDef],
}

/// The look of a one-dimensional master that draws its own figure along its line: no ends, the pattern and weight its spec gives (M13).
pub(super) const fn line_look(pattern: u8, weight_pt: f64) -> ConnectorLook {
    ConnectorLook {
        begin: LineEnd::None,
        end: LineEnd::None,
        pattern,
        guard_pattern: false,
        route: Route::Page,
        weight_pt: Some(weight_pt),
        compound: None,
    }
}
