//! The pages of a file that has diagrams: each shows what its shapes and edges name, where they say.

use std::collections::{HashMap, HashSet};

use super::Shown;
use crate::error::Error;
use crate::geometry::{Extent, Scale, strip, thicknesses, units_per_inch};
use crate::limits::MAX_PAGES;
use crate::model::{End, Label, Lane, Link, Page, Place, Pool};
use crate::notes::class;
use crate::raw::{Bounds, Drawn, Owner, RawDiagram, RawEdge, RawShape, Ref};
use crate::resolve::{Model, Thing};

pub(super) fn pages(model: &mut Model<'_>, shown: &mut Shown) -> Result<Vec<Page>, Error> {
    let diagrams = std::mem::take(&mut model.raw.diagrams);
    let mut pages = Vec::new();
    for diagram in &diagrams {
        if let Some(Owner::Choreography) = diagram.plane.as_ref().and_then(|plane| model.raw.owner(plane)) {
            model.raw.notes.add(class::ELEMENT_UNSUPPORTED, "choreography");
            continue;
        }
        if pages.len() >= MAX_PAGES {
            model.raw.notes.add(class::DIAGRAMS_DROPPED, &diagram.name);
            let of = diagram.shapes.iter().map(|shape| shape.of).chain(diagram.edges.iter().map(|edge| edge.of));
            let dropped: Vec<Thing> = of.flatten().filter_map(|of| thing(model.raw.owner(&of))).collect();
            shown.things.extend(dropped);
            continue;
        }
        pages.push(Plan::new(diagram, &diagrams, model).page(shown)?);
    }
    Ok(pages)
}

fn thing(owner: Option<Owner>) -> Option<Thing> {
    Some(match owner? {
        Owner::Node(at) => Thing::Node(at),
        Owner::Flow(at) => Thing::Flow(at),
        Owner::Participant(at) => Thing::Participant(at),
        Owner::Lane(at) => Thing::Lane(at),
        _ => return None,
    })
}

struct Plan<'d, 'a, 'm> {
    diagram: &'d RawDiagram<'a>,
    diagrams: &'d [RawDiagram<'a>],
    model: &'m mut Model<'a>,
impl<'d, 'a, 'm> Plan<'d, 'a, 'm> {
    fn new(diagram: &'d RawDiagram<'a>, diagrams: &'d [RawDiagram<'a>], model: &'m mut Model<'a>) -> Plan<'d, 'a, 'm> {
    fn page(mut self, shown: &mut Shown) -> Result<Page, Error> {
/// Where a shape is: its box, or, when the file's is none, its corner.
fn place(shape: &RawShape<'_>, scale: &Scale) -> Place {
    match shape.bounds.valid() {
        Some(bounds) => Place::At(scale.frame(&bounds)),
        None => Place::Corner(shape.bounds.corner().map_or_else(|| scale.corner(), |corner| scale.point(corner))),
    }
}

/// A pool of the page before it is placed.
struct Enclosure<'d, 'a> {
    label: Label,
    many: bool,
    is_vertical: bool,
    /// The participant's shape. `None` for a pool made round lanes that have none.
    shape: Option<&'d RawShape<'a>>,
    lanes: Vec<(usize, &'d RawShape<'a>)>,
}

impl Enclosure<'_, '_> {
    fn placed(self, model: &Model<'_>, scale: &Scale) -> Pool {
    }
}
