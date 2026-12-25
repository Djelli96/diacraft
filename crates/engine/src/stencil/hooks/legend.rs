//! **A legend mark that rides**: the drag law of a mark's handle let go on a connection point. Every mark of the Legend Shapes stencil has it;
//! the Legend box has none.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, Owner, RowKey, Shape, ShapeRef, SheetRef};
use serde_json::{Value, json};

use super::frame::{from_pin, turned};
use crate::draw::{Reader, units_per_inch};

/// How near a connection point a mark's handle must end for the mark to ride on it, in inches on paper.
const REACH: f64 = 0.1;
/// The most shapes of a page a drag looks at for a point to ride on.
const MAX_LOOKED: usize = 4_096;
/// The most connection rows a drag reads over all those shapes: a master of 100,000 rows must not cost 100,000 for each of its instances.
const MAX_ROWS_READ: usize = 65_536;

/// The shapes of `page` a mark may ride on, with where each stands: every shape but the mark `id` and what it holds, the members of groups among them, each group before its members.
fn others(doc: &Document, page: u32, id: u32) -> impl Iterator<Item = (ShapeRef, &Arc<Shape>)> {
    fn place<'a>(path: &[u32], (index, shape): (usize, &'a Arc<Shape>)) -> (Vec<u32>, &'a Arc<Shape>) {
        let mut to = path.to_vec();
        to.push(u32::try_from(index).unwrap_or(u32::MAX));
        (to, shape)
    }
    let mut waiting: Vec<(Vec<u32>, &Arc<Shape>)> =
        doc.page(page).into_iter().flat_map(|p| p.shapes.iter().enumerate()).map(|held| place(&[], held)).collect();
    waiting.reverse();
    std::iter::from_fn(move || {
        loop {
            let (path, shape) = waiting.pop()?;
            if shape.id == id {
                continue;
            }
            let members: Vec<_> = shape.children.iter().enumerate().map(|held| place(&path, held)).collect();
            waiting.extend(members.into_iter().rev());
            return Some((ShapeRef { owner: Owner::Page(page), path }, shape));
        }
    })
}

/// The writes that make a legend mark ride on the connection point nearest the place its handle is dragged to, within [`REACH`]: its pin follows the point of the
/// other shape, with the handle at the mark's bottom-left corner on it. `None` where no point is near, which leaves the drag to the generic rule.
pub(super) fn ride_writes(master: &str, doc: &Document, page: u32, id: u32, row: &str, delta: (f64, f64)) -> Option<Value> {
    let mark = master.starts_with("legend.") && master != "legend.legend";
    if !mark || (row != "Row_1" && row != "0") {
        return None;
    }
    let at = doc.find_shape(Owner::Page(page), id)?;
    // One reader for the mark and every shape of the page, each read where it stands in the page's list: the page is not searched for any of them.
    let reader = Reader::new(doc);
    let me = SheetRef::Shape(at.clone());
    let handle = |cell: &str| reader.addr_number(&me, &CellAddr::in_row("Control", None, RowKey::name("Row_1"), cell));
    // Where the handle is let go, on the page, through the mark's own turn and flips.
    let target = reader.to_page(&at, (handle("X") + delta.0, handle("Y") + delta.1));
    let near = REACH * units_per_inch(doc, page);
    let mut rows_left = MAX_ROWS_READ;
    let mut best: Option<(f64, u32, u32)> = None;
    for (there, shape) in others(doc, page, id).take(MAX_LOOKED) {
        let rows = reader.connection_rows(&there);
        // A shape past what is left of the budget is passed over, and its rows are not read.
        if rows == 0 || rows > rows_left {
            continue;
        }
        rows_left -= rows;
        for point in reader.connection_points_within(&there, rows).unwrap_or_default() {
            let far = (point.x - target.0).hypot(point.y - target.1);
            if far <= near && best.is_none_or(|(least, ..)| far < least) {
                best = Some((far, shape.id, point.index));
            }
        }
    }
    let (_, other, index) = best?;
    let n = index + 1;
    // The handle's place from the mark's pin, as the mark's flips and turn leave it now and later.
    let own = from_pin("", ("Controls.Row_1", "Controls.Row_1.Y"), ("IF(FlipX,-1,1)", "IF(FlipY,-1,1)"));
    let (off_x, off_y) = turned(&own, "Angle");
    // The point on the page, as a glued end reads it: it follows the moves, turns, flips and sizes of the shape that holds it.
    let point = format!("PAR(PNT(Sheet.{other}!Connections.X{n},Sheet.{other}!Connections.Y{n}))");
    let writes = [("PinX", format!("PNTX({point})-({off_x})")), ("PinY", format!("PNTY({point})-({off_y})"))];
    Some(
        json!({"writes": writes.iter().map(|(cell, formula)| json!({"page": page, "id": id, "cell": cell, "formula": formula})).collect::<Vec<_>>()}),
    )
}
