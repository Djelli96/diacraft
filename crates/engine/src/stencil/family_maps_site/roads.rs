//! Item 8; DiaCraft's own multiples, the reference's are not known: a road's or a metro
//! line's width is thin, standard, thick or custom, chosen in its menu (`User.RoadSize` 0 to 3). The page's own Shape Data row Road Width (`Prop.RoadThickness`) or Metro Width
//! (`Prop.MetroThickness`) holds the base width, which a drop of the first road onto the page adds (`Catalog::page_data`): a road's own row of that name reads it (`ThePage!`), and its
//! default when the page has none. Thin is the base width, standard twice it, thick three times it; custom is what the width handle was dragged to (`User.CustomWidth`). The width is
//! the road's line weight, and a one-dimensional road's thickness as well. A change of the page's base width changes every road on the page that follows it.
//!
//! The width handle's drag ("custom lets a handle ... set it") is the family's own law ([`control_drag_writes`]): it makes the road custom and its width twice the handle's
//! distance from the edge or the middle its behaviour code names; the handle then sits on the road's edge.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SheetRef};

use super::spec::Handle;

/// The handle a road's width is dragged by.
const HANDLE: &str = "Row_1";

/// The writes of a drag of a road's width handle, as one `sheet.set_cells` request; `None` for any other handle.
pub(super) fn control_drag_writes(handle: &Handle, doc: &Document, page: u32, id: u32, row: &str, delta: (f64, f64)) -> Option<serde_json::Value> {
    if row != HANDLE || !matches!(handle.tip, "Modify Road Width" | "Modify Metro Line Width") {
        return None;
    }
    let at = doc.find_shape(Owner::Page(page), id)?;
    let me = SheetRef::Shape(at.clone());
    let res = Resolver::new(doc);
    let number = |addr: CellAddr| res.resolve(&me, &addr)?.value.cell?.value.as_ref()?.number();
    let hx = number(CellAddr::in_row("Control", None, RowKey::name(HANDLE), "X"))?;
    let hy = number(CellAddr::in_row("Control", None, RowKey::name(HANDLE), "Y"))?;
    let height = number(CellAddr::direct("Height"))?;
    let (dx, dy) = crate::draw::Reader::new(doc).pose(&me).down_vector(delta);
    let (x, y) = (hx + dx, hy + dy);
    let one_d = doc.shape(&at).is_some_and(|s| s.sheet.cell("BeginX").is_some());
    let offset = if one_d {
        (y - height * 0.5).abs()
    } else {
        match (handle.xcon, handle.ycon) {
            (_, 7) => y,
            (_, 8) => (y - height * 0.5).abs(),
            (_, 9) => height - y,
            (7, _) => x,
            _ => return None,
        }
    };
    // The offset is a length of the shape, which follows the drop factor; the width is the road's line weight.
    let factor = number(CellAddr::direct("DropOnPageScale")).filter(|n| n.is_finite() && *n > 0.0).unwrap_or(1.0);
    let width = (2.0 * offset / factor).max(0.001);
    if !width.is_finite() {
        return None;
    }
    Some(serde_json::json!({"writes": [
        {"page": page, "id": id, "cell": "User.RoadSize", "formula": "3"},
        {"page": page, "id": id, "cell": "User.CustomWidth", "formula": format!("{} in", crate::stencil::number_text(width))}
    ]}))
}
