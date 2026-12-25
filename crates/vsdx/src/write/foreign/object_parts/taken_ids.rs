//! A row that has the `Id` an object of a page or master names.
//!
//! A save frees the `Id` of an object that was deleted, and a later one may give the number to a picture or to a master. Only the shape of the object names the `Id` in the drawing, so when an undo
//! brings the shape back the object has its `Id` again, and **the other row gives way**: it goes to a free number, leads where it led, and what names it in the part is written with that number.
//! A master or a background page is named by no number. A row that nothing names any more goes with the others of its kind when the part is written (`picture_rows.rs`).

use std::collections::HashMap;

use diacraft_opc::name::{fold, resolve};
use diacraft_opc::xml::{El, Node};

use crate::ns::{NS_REL, Scope};
use crate::write::plan::Body;
use crate::write::trees::parts::{RelRow, Tree};
use crate::write::{Plan, R, WriteError};

impl Plan<'_> {
    /// Gives the page or master part `part` the rows `rows`, each under its own `Id`. A row of the part that has such an `Id` and leads elsewhere takes a free one.
    pub(super) fn give_rows_to(&mut self, part: &str, rows: Vec<RelRow>) -> R<()> {
        let there: HashMap<String, RelRow> = self.rels_mut(part)?.rows().into_iter().rev().map(|row| (row.id.clone(), row)).collect();
        let rows: Vec<RelRow> = rows.into_iter().filter(|row| !there.get(&row.id).is_some_and(|held| same_lead(part, held, row))).collect();
        let (taken, free): (Vec<RelRow>, Vec<RelRow>) = rows.into_iter().partition(|row| there.contains_key(&row.id));
        let tree = self.rels_mut(part)?;
        // The numbers that are free are taken first, so that a row that gives way is given none of them.
        for row in &free {
            tree.add_row(row);
        }
        if taken.is_empty() {
            return Ok(());
        }
        let moved = tree.make_way(&taken.iter().map(|row| row.id.as_str()).collect());
        let moved = moved.ok_or(WriteError::Limit("no relationship id was left for a row whose id an object has"))?;
        for row in &taken {
            tree.add_row(row);
        }
        self.rename_ids(part, &moved)
    }

    /// Writes the part `part` as the file has it with the relationship `Id`s that `moved` names changed. The shape that the old `Id` belongs to from now on is not in it yet.
    fn rename_ids(&mut self, part: &str, moved: &HashMap<String, String>) -> R<()> {
        let Some(bytes) = self.bytes_of(part) else { return Ok(()) };
        let mut tree = Tree::parse(part, bytes)?;
        if rename_in(&mut tree.root, &Scope::empty(), moved) {
            let bytes = tree.bytes(part)?;
            // The patch of the part, which follows, counts it among the parts written.
            self.bodies.insert(fold(part), Body::New(bytes));
        }
        Ok(())
    }
}

/// Whether two rows of `part` lead to one place by one type.
pub(super) fn same_lead(part: &str, a: &RelRow, b: &RelRow) -> bool {
    let target = |row: &RelRow| if row.external { None } else { resolve(part, &row.target).map(|name| fold(&name)) };
    a.ty == b.ty && a.external == b.external && (a.target == b.target || (target(a).is_some() && target(a) == target(b)))
}

/// Changes the relationship `Id`s in `element`, and in the elements in it, that `moved` names: the values of the attributes in the relationships namespace. → whether one changed. The parser bounds
/// how deep the elements are.
fn rename_in(element: &mut El, outer: &Scope, moved: &HashMap<String, String>) -> bool {
    let scope = outer.enter(element);
    let mut changed = false;
    for (name, value) in &mut element.attrs {
        if let Some((prefix, local)) = name.split_once(':')
            && prefix != "xmlns"
            && let Some(new) = moved.get(value.as_str())
            && scope.is_attr_in(name, local, NS_REL)
        {
            value.clone_from(new);
            changed = true;
        }
    }
    for child in &mut element.children {
        if let Node::El(child) = child {
            changed |= rename_in(child, &scope, moved);
        }
    }
    changed
}
