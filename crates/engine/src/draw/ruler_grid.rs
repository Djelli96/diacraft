//! The Ruler & Grid dialog's cells: the page's ten `Ruler & Grid` cells
//! Read and written per axis in the dialog's words.
//!
//! | The dialog's field | Cells | Values |
//! |---|---|---|
//! | Grid spacing | `XGridDensity`, `YGridDensity` | Fine 8, Normal 4, Coarse 2, Fixed 0 |
//! | Minimum spacing | `XGridSpacing`, `YGridSpacing` | a length of 0 or more; more than 0 for a fixed grid |
//! | Grid origin | `XGridOrigin`, `YGridOrigin` | a length from the page's left edge, and up from its bottom edge, of either sign |
//! | Subdivisions | `XRulerDensity`, `YRulerDensity` | Fine 32, Normal 16, Coarse 8 (the dialog's list has no Fixed) |
//! | Ruler zero | `XRulerOrigin`, `YRulerOrigin` | as Grid origin |
//!
//! **Reading.** A cell no sheet on the page's way holds reads the root's (densities 8 and 32, lengths 0), and a density no list names is read as
//! the grid and the ruler draw it ([`crate::snap::GridCells`]): a grid density that rounds to 0 is Fixed, to 2 Coarse, to 8 Fine and anything else Normal;
//! a ruler density that rounds to 32 is Fine, to 8 Coarse and anything else Normal. **Writing.** Only a value that differs from the one the page reads is written,
//! each as a constant of the page's own sheet (a density as a plain number, a length in the page's drawing unit, the `U` of `DrawingScale`), so that a value the
//! page holds already writes nothing. Every length here is in **drawing inches**; the commands turn paper inches into them at their edge.

use diacraft_doc::{Cell, CellAddr, CellEdit, Document, SheetRef, Value};
use diacraft_units::{Measure, Unit};

use super::{MAX_COORD, Problem, Reader, require_page, write_cells};
use crate::snap::GridCells;

/// Two values the same, as a dialog's draft and a cell's value are compared: within a billionth of the larger, or of 1.
const SAME: f64 = 1.0e-9;

/// The dialog's Grid spacing: what kind of grid an axis has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GridKind {
    Fine,
    Normal,
    Coarse,
    Fixed,
}

impl GridKind {
    /// The four, in the order of the dialog's list.
    pub const ALL: [GridKind; 4] = [GridKind::Fine, GridKind::Normal, GridKind::Coarse, GridKind::Fixed];

    /// The word a command takes and answers.
    pub fn word(self) -> &'static str {
        match self {
            GridKind::Fine => "fine",
            GridKind::Normal => "normal",
            GridKind::Coarse => "coarse",
            GridKind::Fixed => "fixed",
        }
    }

    /// The caption the dialog's list shows.
    pub fn caption(self) -> &'static str {
        match self {
            GridKind::Fine => "Fine",
            GridKind::Normal => "Normal",
            GridKind::Coarse => "Coarse",
            GridKind::Fixed => "Fixed",
        }
    }

    /// The cell's value.
    pub fn density(self) -> f64 {
        match self {
            GridKind::Fine => 8.0,
            GridKind::Normal => 4.0,
            GridKind::Coarse => 2.0,
            GridKind::Fixed => 0.0,
        }
    }

    /// The kind a cell's value is drawn as: rounded, 0 Fixed, 2 Coarse, 8 Fine, and any other number Normal (as `snap/grid.rs` reads it).
    pub fn of_density(density: f64) -> GridKind {
        if !density.is_finite() {
            return GridKind::Normal;
        }
        let rounded = density.round();
        if rounded == 0.0 {
            GridKind::Fixed
        } else if rounded == 2.0 {
            GridKind::Coarse
        } else if rounded == 8.0 {
            GridKind::Fine
        } else {
            GridKind::Normal
        }
    }

    /// The kind a word names, in any case.
    pub fn from_word(word: &str) -> Option<GridKind> {
        GridKind::ALL.into_iter().find(|k| k.word().eq_ignore_ascii_case(word.trim()))
    }
}

/// The dialog's Subdivisions: how finely a ruler is ticked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Subdivisions {
    Fine,
    Normal,
    Coarse,
}

impl Subdivisions {
    /// The three, in the order of the dialog's list.
    pub const ALL: [Subdivisions; 3] = [Subdivisions::Fine, Subdivisions::Normal, Subdivisions::Coarse];

    /// The word a command takes and answers.
    pub fn word(self) -> &'static str {
        match self {
            Subdivisions::Fine => "fine",
            Subdivisions::Normal => "normal",
            Subdivisions::Coarse => "coarse",
        }
    }

    /// The caption the dialog's list shows.
    pub fn caption(self) -> &'static str {
        match self {
            Subdivisions::Fine => "Fine",
            Subdivisions::Normal => "Normal",
            Subdivisions::Coarse => "Coarse",
        }
    }

    /// The cell's value.
    pub fn density(self) -> f64 {
        match self {
            Subdivisions::Fine => 32.0,
            Subdivisions::Normal => 16.0,
            Subdivisions::Coarse => 8.0,
        }
    }

    /// The ticks a cell's value is drawn with: rounded, 32 Fine, 8 Coarse, and any other number Normal (as `snap/grid.rs` reads it).
    pub fn of_density(density: f64) -> Subdivisions {
        if !density.is_finite() {
            return Subdivisions::Normal;
        }
        let rounded = density.round();
        if rounded == 32.0 {
            Subdivisions::Fine
        } else if rounded == 8.0 {
            Subdivisions::Coarse
        } else {
            Subdivisions::Normal
        }
    }

    /// The subdivisions a word names, in any case.
    pub fn from_word(word: &str) -> Option<Subdivisions> {
        Subdivisions::ALL.into_iter().find(|k| k.word().eq_ignore_ascii_case(word.trim()))
    }
}

/// One axis of the dialog as the page reads it. Lengths are drawing inches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AxisSettings {
    pub grid: GridKind,
    /// `XGridDensity` or `YGridDensity` as the page reads it.
    pub grid_density: f64,
    pub min_spacing: f64,
    pub grid_origin: f64,
    pub subdivisions: Subdivisions,
    /// `XRulerDensity` or `YRulerDensity` as the page reads it.
    pub ruler_density: f64,
    pub ruler_zero: f64,
}

/// The dialog's fields for both axes, and the unit the page's lengths are shown in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RulerGrid {
    pub x: AxisSettings,
    pub y: AxisSettings,
    /// The page's drawing unit: `DrawingScale`'s `U` when it names a length, else the inch.
    pub unit: Unit,
}

/// What a call changes on one axis; `None` leaves a field as it is. Lengths are drawing inches.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AxisChange {
    pub grid: Option<GridKind>,
    pub min_spacing: Option<f64>,
    pub grid_origin: Option<f64>,
    pub subdivisions: Option<Subdivisions>,
    pub ruler_zero: Option<f64>,
}

impl AxisChange {
    pub fn is_empty(&self) -> bool {
        *self == AxisChange::default()
    }
}

/// A field of the dialog that holds a length.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LengthField {
    MinSpacing,
    GridOrigin,
    RulerZero,
}

/// Why a length is refused, in words that follow the field's name ("Minimum spacing (Horizontal) must be 0 or more"). `fixed` is whether the axis's grid is
/// Fixed once the call is made. `None`: the length is taken. The window and the command ask the same rule.
pub fn length_refusal(field: LengthField, drawing_inches: f64, fixed: bool) -> Option<&'static str> {
    if !drawing_inches.is_finite() {
        return Some("must be a number");
    }
    if drawing_inches.abs() > MAX_COORD {
        return Some("is too large");
    }
    match field {
        LengthField::MinSpacing if drawing_inches < 0.0 => Some("must be 0 or more"),
        LengthField::MinSpacing if fixed && drawing_inches <= 0.0 => Some("must be more than 0 for a fixed grid"),
        _ => None,
    }
}

/// The page's dialog fields, as the page reads its cells (a page that holds none reads the root's).
pub fn ruler_grid(doc: &Document, page: u32) -> Result<RulerGrid, Problem> {
    require_page(doc, page)?;
    let reader = Reader::new(doc);
    let cells = GridCells::read(&reader, page);
    let axis = |pick: fn((f64, f64)) -> f64| AxisSettings {
        grid: GridKind::of_density(pick(cells.density)),
        grid_density: pick(cells.density),
        min_spacing: pick(cells.spacing),
        grid_origin: pick(cells.origin),
        subdivisions: Subdivisions::of_density(pick(cells.ruler_density)),
        ruler_density: pick(cells.ruler_density),
        ruler_zero: pick(cells.ruler_origin),
    };
    Ok(RulerGrid { x: axis(|p| p.0), y: axis(|p| p.1), unit: cells.ruler_unit })
}

/// The cells of one axis: grid density, grid spacing, grid origin, ruler density, ruler origin.
const X_CELLS: [&str; 5] = ["XGridDensity", "XGridSpacing", "XGridOrigin", "XRulerDensity", "XRulerOrigin"];
const Y_CELLS: [&str; 5] = ["YGridDensity", "YGridSpacing", "YGridOrigin", "YRulerDensity", "YRulerOrigin"];

/// A refusal of the call, naming the axis: `(true, ...)` for the vertical one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub vertical: bool,
    pub field: LengthField,
    pub why: &'static str,
}

/// Checks a call against the page's fields: every length given, and the spacing of an axis whose kind or spacing the call names (a fixed grid needs a spacing more
/// than 0; a fixed grid with none that a file holds is let be while the call does not touch it). `Err` names the first field refused.
pub fn check(now: &RulerGrid, x: &AxisChange, y: &AxisChange) -> Result<(), Refusal> {
    for (vertical, held, change) in [(false, &now.x, x), (true, &now.y, y)] {
        let fixed = change.grid.unwrap_or(held.grid) == GridKind::Fixed;
        let touches_spacing = change.grid.is_some() || change.min_spacing.is_some();
        let spacing = change.min_spacing.unwrap_or(held.min_spacing);
        let mut lengths = vec![(LengthField::GridOrigin, change.grid_origin), (LengthField::RulerZero, change.ruler_zero)];
        if touches_spacing {
            lengths.insert(0, (LengthField::MinSpacing, Some(spacing)));
        }
        for (field, value) in lengths {
            if let Some(v) = value
                && let Some(why) = length_refusal(field, v, fixed)
            {
                return Err(Refusal { vertical, field, why });
            }
        }
    }
    Ok(())
}

fn same(a: f64, b: f64) -> bool {
    (a - b).abs() <= SAME * a.abs().max(b.abs()).max(1.0)
}

/// Writes what the call changes into page `page`, as constants of its own sheet: only the fields whose value differs from what the page reads (a call that asks
/// for what is there writes nothing). → how many cells were written. A refusal is [`Problem::bad`] with the words of [`check`], `key` naming the field for the
/// caller (`key(vertical, field)`).
pub fn set_ruler_grid(
    doc: &mut Document,
    page: u32,
    x: &AxisChange,
    y: &AxisChange,
    key: impl Fn(bool, LengthField) -> String,
) -> Result<usize, Problem> {
    let now = ruler_grid(doc, page)?;
    check(&now, x, y).map_err(|r| Problem::bad(format!("{} {}", key(r.vertical, r.field), r.why)))?;
    let sheet = SheetRef::Page(page);
    // A length is written in the page's drawing unit where `DrawingScale` names one, so the ShapeSheet shows it as the rulers do.
    let unit = (now.unit.measure() == Measure::Length).then(|| now.unit.code());
    let mut writes: Vec<(SheetRef, CellAddr, CellEdit)> = Vec::new();
    for (cells, held, change) in [(X_CELLS, &now.x, x), (Y_CELLS, &now.y, y)] {
        let [grid_density, grid_spacing, grid_origin, ruler_density, ruler_origin] = cells;
        let wanted = [
            (grid_density, change.grid.map(GridKind::density), held.grid_density, false),
            (grid_spacing, change.min_spacing, held.min_spacing, true),
            (grid_origin, change.grid_origin, held.grid_origin, true),
            (ruler_density, change.subdivisions.map(Subdivisions::density), held.ruler_density, false),
            (ruler_origin, change.ruler_zero, held.ruler_zero, true),
        ];
        for (name, value, held, length) in wanted {
            let Some(value) = value else { continue };
            if same(value, held) {
                continue;
            }
            let number = Value::from_number(value).ok_or_else(|| Problem::bad(format!("`{name}` must be a number")))?;
            let edit = match (length, unit) {
                (true, Some(code)) => CellEdit::Cell(Cell::constant(number).with_unit(code)),
                _ => CellEdit::Value(number),
            };
            writes.push((sheet.clone(), CellAddr::direct(name), edit));
        }
    }
    let written = writes.len();
    if written > 0 {
        write_cells(doc, writes)?;
    }
    Ok(written)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    #[test]
    fn a_density_reads_as_the_grid_and_the_ruler_draw_it() {
        for (d, k) in [
            (0.0, GridKind::Fixed),
            (0.4, GridKind::Fixed),
            (-0.4, GridKind::Fixed),
            (2.0, GridKind::Coarse),
            (4.0, GridKind::Normal),
            (8.0, GridKind::Fine),
        ] {
            assert_eq!(GridKind::of_density(d), k, "{d}");
        }
        for d in [10.0, 1.0, 3.0, -2.0, 1.0e300, f64::NAN, f64::INFINITY] {
            assert_eq!(GridKind::of_density(d), GridKind::Normal, "{d}");
        }
        for (d, k) in [
            (32.0, Subdivisions::Fine),
            (16.0, Subdivisions::Normal),
            (8.0, Subdivisions::Coarse),
            (20.0, Subdivisions::Normal),
            (0.0, Subdivisions::Normal),
        ] {
            assert_eq!(Subdivisions::of_density(d), k, "{d}");
        }
        assert_eq!(Subdivisions::of_density(f64::NAN), Subdivisions::Normal);
        for k in GridKind::ALL {
            assert_eq!(GridKind::of_density(k.density()), k);
            assert_eq!(GridKind::from_word(k.word()), Some(k));
            assert_eq!(GridKind::from_word(&k.caption().to_uppercase()), Some(k));
        }
        for k in Subdivisions::ALL {
            assert_eq!(Subdivisions::of_density(k.density()), k);
            assert_eq!(Subdivisions::from_word(k.word()), Some(k));
        }
        assert_eq!(Subdivisions::from_word("fixed"), None);
        assert_eq!(GridKind::from_word("medium"), None);
    }

    #[test]
    fn a_length_is_refused_only_out_of_its_range() {
        use LengthField::{GridOrigin, MinSpacing, RulerZero};
        assert_eq!(length_refusal(MinSpacing, 0.0, false), None);
        assert_eq!(length_refusal(MinSpacing, 0.0, true), Some("must be more than 0 for a fixed grid"));
        assert_eq!(length_refusal(MinSpacing, -0.1, false), Some("must be 0 or more"));
        assert_eq!(length_refusal(MinSpacing, 0.5, true), None);
        assert_eq!(length_refusal(GridOrigin, -600.0, false), None, "negative origins occur");
        assert_eq!(length_refusal(RulerZero, MAX_COORD, false), None);
        assert_eq!(length_refusal(RulerZero, -MAX_COORD * 2.0, false), Some("is too large"));
        assert_eq!(length_refusal(GridOrigin, f64::NAN, false), Some("must be a number"));
    }
}
