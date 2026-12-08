//! Silt Chain's functional border keeps its page-local Height and H1 X as the two editable results of a grip adjustment.
//! Ordinary resizing keeps the guarded height. A typed X-only edit changes the run independently.

use super::super::{MasterSpec, MemberSpec, OwnedPath, length, put};
use super::{Frame, Ink, WHOLE, apply, filled, member, stroked};
use diacraft_doc::{Cell, CellAddr, Document, Owner, Resolver, RowKey, Shape, SheetRef};
use std::sync::Arc;

fn stop() -> Vec<OwnedPath> {
    vec![Frame::new(1.0, 4.0).disk((0.5, 2.0), 0.24)]
}
fn chain() -> Vec<OwnedPath> {
    let f = Frame::new(15.0, 1.0);
    let mut marks = Vec::new();
    for i in 0..15 {
        let x = f64::from(i);
        marks.extend(f.run(&[(x, 0.5), (x + 0.5, 0.70), (x + 1.0, 0.5), (x + 0.5, 0.30), (x, 0.5)]));
    }
    vec![super::path(false, super::Flag::Off, marks)]
}
pub(super) static MEMBERS: [MemberSpec; 3] = [member("Left stop", WHOLE, stop), member("Chain", WHOLE, chain), member("Right stop", WHOLE, stop)];

pub(super) fn paint(spec: &MasterSpec, shape: &mut Shape) {
    // Every member spans the frame vertically. A terminal's own width is a quarter of the border height, bounded to a fifth of its width.
    let end = "MIN(Sheet.5!Height*0.25,Sheet.5!Width*0.2)";
    let extent = format!("(Sheet.5!Width-2*{end})*MAX(0.1,MIN(1,Sheet.5!Controls.Length.X/(Sheet.5!Width*0.131)))");
    for (index, (width, pin)) in
        [(end.to_owned(), format!("{end}/2")), (extent.clone(), format!("{end}+({extent})/2")), (end.to_owned(), format!("1.5*{end}+{extent}"))]
            .into_iter()
            .enumerate()
    {
        let Some(member) = shape.children.get_mut(index) else {
            continue;
        };
        let member = Arc::make_mut(member);
        apply(if index == 1 { stroked(Ink::Teal, 2.0) } else { filled(Ink::Black) }, member);
        let cells = &mut Arc::make_mut(&mut member.sheet).cells;
        if index == 1 {
            put(cells, "LineWeight", length(2.0 * spec.width / 300.0));
        }
        for (name, expr) in [("PinX", pin), ("Width", width)] {
            put(cells, name, Cell::with_formula(&format!("GUARD({expr})"), None));
        }
    }
}

impl MasterSpec {
    /// The two actual cell writes for a local drag of Silt Chain's top Length grip, suitable for a single `sheet.set_cells` call.
    /// This operates on the selected actual page instance. Document-local predecessors without the Length row and selected members have no such operation.
    /// The native strip takes signed local travel as its thickness change. The measured metric example does not establish a universal transfer law.
    pub fn border_control_writes(
        &self,
        doc: &Document,
        page: u32,
        shape_id: u32,
        member: Option<u32>,
        row: &str,
        delta: (f64, f64),
    ) -> Option<serde_json::Value> {
        if self.id != "embellishments.silt-chain" || member.is_some() || row != "Length" {
            return None;
        }
        let at = doc.find_shape(Owner::Page(page), shape_id)?;
        let shape = doc.shape(&at)?;
        if shape.children.is_empty() {
            return None;
        }
        let master = doc.master(shape.master?)?;
        let guid = self.guid();
        if ![master.unique_id.as_deref(), master.raw.get("BaseID")].into_iter().flatten().any(|id| id.eq_ignore_ascii_case(&guid)) {
            return None;
        }
        let res = Resolver::new(doc);
        let sheet = SheetRef::Shape(at);
        let number = |addr: CellAddr| res.resolve(&sheet, &addr)?.value.cell?.value.as_ref()?.number();
        let (w, h) = (number(CellAddr::direct("Width"))?, number(CellAddr::direct("Height"))?);
        let grip_x = number(CellAddr::in_row("Control", None, RowKey::name("Length"), "X"))?;
        let (dx, dy) = delta;
        let limit = crate::draw::MAX_COORD;
        if ![w, h, grip_x, dx, dy].iter().all(|n| n.is_finite() && n.abs() <= limit) || w <= 0.0 || h <= 0.0 || (dx == 0.0 && dy == 0.0) {
            return None;
        }
        let moved = (grip_x + dx).clamp(0.0, w);
        let sign = if dx.abs() >= dy.abs() { dx.signum() } else { dy.signum() };
        let thickness = (h + sign * dx.hypot(dy)).clamp(h.min(1.0 / 254.0), limit);
        Some(serde_json::json!({"writes":[
            {"page":page,"id":shape_id,"cell":"Controls.Length.X","formula":format!("{moved} in")},
            {"page":page,"id":shape_id,"cell":"Height","formula":format!("GUARD({thickness} in)"),"force":true}
        ]}))
    }
}
