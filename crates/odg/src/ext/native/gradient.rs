//! **The 0 of `FillGradientEnabled` over a gradient** that a shape takes from above it (its master, a style sheet, a theme) is no default: it is the
//! "no gradient" a person chose. DiaCraft's data carries it and the markup says `draw:fill="solid"`, so that another program sees the solid fill and a
//! read gives no gradient back (`docs/diacraft-format.md` 7.3).

use diacraft_doc::{Cell, CellAddr, FormulaSlot, Resolver, SheetRef, Source, Value, cell_info};

use crate::ext::fingerprint::{Key, cell_fp};
use crate::ext::names::Gone;
use crate::ext::payload::Tier2;
use crate::write::styling::stylemap::{Op, fill_ops};

const CELL: &str = "FillGradientEnabled";

/// What a new shape takes from above it, as far as its tier 2 depends on it.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Above {
    /// The shape takes a gradient, so its own 0 says something.
    pub(crate) gradient: bool,
    /// The markup says `draw:fill="solid"` for the 0.
    solid: bool,
    /// The markup says `draw:fill="solid"` for the 0 and the shape holds no `FillPattern`, where what it inherits is no constant 1: a read gives
    /// the shape the constant 1 for the markup, and the data says that the shape holds none.
    pattern_unsaid: bool,
}

impl Above {
    pub(crate) fn of(res: &Resolver<'_>, at: &SheetRef, sheet: &diacraft_doc::Sheet) -> Above {
        let gradient = gradient_above(res, at);
        let solid = says_solid(res, at, sheet);
        let pattern_unsaid = solid
            && sheet.cells.get("FillPattern").is_none()
            && res.resolve_or_root(at, &CellAddr::direct("FillPattern")).is_some_and(|found| number_of(found.value.cell) != Some(1.0));
        Above { gradient, solid, pattern_unsaid }
    }

    /// The item that says the shape holds no `FillPattern`, where the data is to say so.
    pub(super) fn pattern_unsaid(self) -> Option<Gone> {
        self.pattern_unsaid.then(|| Gone::Cell("FillPattern".to_owned()))
    }

    /// Stamps `FillPattern` with the constant 1 a read makes of `draw:fill="solid"`, so that another program's change of the fill wins over it: the
    /// item that says the shape holds none, and a pattern no attribute says (a hatch of no form of its own), whose stamp would else be of no attribute.
    pub(super) fn stamp_solid(self, t: &mut Tier2) {
        let key = Key::Cell("FillPattern".to_owned()).attr();
        let no_attribute = self.solid && t.fps.get(&key).is_some_and(|fp| *fp == cell_fp("FillPattern", None).text());
        if self.pattern_unsaid || no_attribute {
            let one = Value::from_number(1.0).map(Cell::constant);
            t.fps.insert(key, cell_fp("FillPattern", one.as_ref()).text());
        }
    }
}

/// Whether the cell `name` says no more than the default of `FillGradientEnabled`: no cell, or the constant 0, where the shape takes no gradient from
/// above (`above`). A read gives the cell as 0 to a solid fill, so a model that holds none, or the constant 0, is reproduced.
pub(crate) fn default_zero(name: &str, cell: Option<&Cell>, above: bool) -> bool {
    name == CELL && !above && cell.is_none_or(|c| super::constant_near(Some(c), 0.0))
}

/// Whether the shape or style sheet at `at` takes a gradient from what it inherits: its master shape, a style sheet, or a theme through them.
pub fn gradient_above(res: &Resolver<'_>, at: &SheetRef) -> bool {
    let Some(layers) = res.lookup_layers(at, cell_info(None, CELL).class) else { return false };
    let held = layers
        .into_iter()
        .filter(|(source, _)| !matches!(source, Source::Local))
        .find_map(|(_, sheet)| sheet.cells.get(CELL).filter(|c| c.value.is_some() || matches!(c.formula, FormulaSlot::Local(_))));
    held.is_some_and(|cell| match &cell.value {
        Some(v) if v.is_themed() || v.number().is_some_and(|n| n != 0.0) => true,
        _ => matches!(&cell.formula, FormulaSlot::Local(f) if f.calls("THEMEVAL")),
    })
}

/// The number the value of a resolved cell reads as.
pub(crate) fn number_of(cell: Option<&Cell>) -> Option<f64> {
    cell.and_then(|cell| cell.value.as_ref()).and_then(Value::number)
}

/// Whether the markup is to say a solid fill for the sheet at `at`: it holds the constant 0 over a gradient, and it has a fill at all.
fn says_solid(res: &Resolver<'_>, at: &SheetRef, sheet: &diacraft_doc::Sheet) -> bool {
    sheet.cells.get(CELL).is_some_and(|c| super::constant_near(Some(c), 0.0))
        && res.resolve_or_root(at, &CellAddr::direct("FillPattern")).is_none_or(|found| number_of(found.value.cell) != Some(0.0))
        && gradient_above(res, at)
}

/// Adds `draw:fill="solid"` to the attributes `ops` of the new style of the sheet at `at`, where they say no `draw:fill` of their own and the sheet
/// turns off a gradient it would otherwise take.
pub(crate) fn say_solid(ops: &mut Vec<Op>, res: &Resolver<'_>, at: &SheetRef, sheet: &diacraft_doc::Sheet) {
    let said = ops.iter().any(|o| o.ns == crate::read::values::names::Ns::Draw && o.local == "fill");
    if !said && says_solid(res, at, sheet) {
        ops.extend(fill_ops("solid"));
    }
}
