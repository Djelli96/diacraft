//! The two ends of a loop that the file gives no path: each on a side of its node, the end that names a port at that port.
//!
//! The begin takes the first free of the right, top, left and bottom sides, and the end the first free of the top, right, bottom and left sides, as the engine places a loop glued to the whole
//! of its node. When both ends name one port, the end goes to a side of its own, so that the loop has a length and keeps its arrowhead.

use diacraft_dot::look::{EdgeLook, Glue};

use super::nodes::Nodes;
use crate::draw::{EndGlue, ImportedEnd};
use crate::graphpage::loop_sides::{self, Side};
use crate::graphpage::{Meter, NoMemory};

type P = (f64, f64);

/// The ends of the loop `look` at node `node`. `None` when the node is not there.
pub(super) fn ends(nodes: &mut Nodes, node: usize, look: &EdgeLook, meter: &mut Meter) -> Result<Option<(ImportedEnd, ImportedEnd)>, NoMemory> {
    let (Some(shape), Some(place)) = (nodes.shapes.get(node).map(|shape| shape.id), nodes.places.get(node).copied()) else { return Ok(None) };
    let tail = joint(nodes, node, look.tail.glue, meter)?;
    let head = joint(nodes, node, look.head.glue, meter)?;
    let at_port = |(index, at): (u32, P)| ImportedEnd { glue: EndGlue::Point { shape, index }, at };
    let on_side = |side: Side, glue: EndGlue| ImportedEnd { glue, at: side.at };
    let begin = match tail {
        Some(joint) => at_port(joint),
        None => on_side(loop_sides::begin(&place, head.map(|(_, at)| at)), EndGlue::Whole { shape }),
    };
    let end = match head {
        Some(joint) if !look.ends_at_one_port() => at_port(joint),
        // Both ends name one port: the end takes a side of its own, by the point of that side.
        Some(_) => {
            let side = loop_sides::end(&place, Some(begin.at));
            on_side(side, EndGlue::Point { shape, index: side.row })
        }
        None => on_side(loop_sides::end(&place, Some(begin.at)), EndGlue::Whole { shape }),
    };
    Ok(Some((begin, end)))
}

/// The connection point of node `node` that an end is glued to: its row and where it is on the page. `None` for an end glued to the whole node.
fn joint(nodes: &mut Nodes, node: usize, glue: Glue, meter: &mut Meter) -> Result<Option<(u32, P)>, NoMemory> {
    match glue {
        Glue::Whole => Ok(None),
        Glue::Point(point) => nodes.connection(node, point, meter),
    }
}
