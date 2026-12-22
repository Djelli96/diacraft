//! The groups of a file as containers: the cells that make a frame one, and the ties between it and its members.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Cell, Connect, Value};
use diacraft_graphml::Graph;

use super::nodes::Nodes;
use crate::draw::container::{DEFAULT_MARGIN_INCHES, Resize};
use crate::draw::ties::{IN_CONTAINER, MEMBERS, Ties};
use crate::graphpage::cells::put;
use crate::graphpage::{Meter, NoMemory};
use crate::stencil::container::{Side, user_rows_of};
use crate::stencil::plain;

/// What the model holds for a tie, at the frame and at the member.
const TIE_BYTES: usize = 1_024;

/// Makes the shape of each group of `graph` a container that keeps the file's size, with the shapes of the nodes inside it its members. One that a connector is glued to is a shape that routes go
/// round, as any shape that is glued to is.
pub(super) fn dress(graph: &Graph, nodes: &mut Nodes, glue: &[Connect], meter: &mut Meter) -> Result<(), NoMemory> {
    if !graph.nodes.iter().any(|node| node.is_group) {
        return Ok(());
    }
    let mut members = vec![Vec::new(); graph.nodes.len()];
    for (node, shape) in graph.nodes.iter().zip(&nodes.shapes) {
        if let Some(of_group) = node.parent.and_then(|group| members.get_mut(group)) {
            meter.charge(TIE_BYTES)?;
            of_group.push(shape.id);
        }
    }
    let glued: HashSet<u32> = glue.iter().map(|end| end.to_sheet).collect();
    let ids: Vec<u32> = nodes.shapes.iter().map(|shape| shape.id).collect();
    for ((node, shape), held) in graph.nodes.iter().zip(&mut nodes.shapes).zip(&members) {
        let mut ties = Ties::default();
        let group = node.parent.and_then(|group| ids.get(group));
        held.iter().for_each(|member| {
            ties.add(MEMBERS, *member);
        });
        if let Some(group) = group {
            ties.add(IN_CONTAINER, *group);
        }
        let sheet = Arc::make_mut(&mut shape.sheet);
        if !held.is_empty() || group.is_some() {
            put(sheet, "Relationships", Cell::with_formula(&ties.print(), Some(Value::from_text("0"))));
        }
        if node.is_group {
            sheet.push_section(Arc::new(user_rows_of(None, Side::Top, DEFAULT_MARGIN_INCHES, Resize::None.number(), false)));
            if glued.contains(&shape.id) {
                put(sheet, "ObjType", plain(1.0));
            }
        }
    }
    Ok(())
}
