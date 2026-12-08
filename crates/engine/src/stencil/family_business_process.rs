//! **The Business Process stencils** (0.2.6): Compliance, EPC Diagram, Fault Tree Analysis, Cause and Effect Diagram, Audit Diagram, IT Service Management, Process Improvement
//! Flowchart, House of Quality, TQM Diagram, Value Stream Map, Work Flow Diagram and Drill-down Diagram Shapes: 243 masters in 12 stencils, series 448 to 459, closed in a new session, under
//! Business > Business Process (and Business > Drill-down Diagram for the drill-down set).
//!
//! The masters follow `/*.md`: what was observed of each (fields M1 to M14) is data in [`tables`], written by the task's generator from the specs, and every drawing is
//! DiaCraft's own, written from each master's look words (M18). Generic titles replace the framework names: the reference titles stay
//! input keys.
//!
//! * [`tables`]: the masters, their catalogue rows, names, aliases, search words and the finisher's facts ([`spec::Extra`]);
//! * [`figures`] and [`lines`]: the outlines of the shapes of one piece and of the lines;
//! * [`finish`]: what the generic build does not write: margins, alignment, the text block, the control handles, rules a handle moves, hidden data rows and the ends of a slanted line;
//! * [`pictures`]: the pictograms with their name below (Compliance, IT Service Management, Work Flow Diagram), drawn on the workflow family's pen;
//! * [`house`]: the House of Quality, whose matrices grow by whole cells.

mod figures;
mod finish;
mod house;
mod lines;
mod pictures;
mod spec;
mod tables;

use diacraft_doc::Shape;

use super::family::Family;
use super::{MasterSpec, StencilSpec, Units, names, tree};

/// The registration of the family.
pub(super) static FAMILY: Family = Family {
    stencils: &STENCILS,
    stencil_names: &tables::STENCIL_NAMES,
    stencil_aliases: &tables::REFERENCE_TITLES,
    master_names: &tables::NAMES,
    series: &tables::SERIES,
    catalog: &tables::CATALOG,
    aliases: &tables::ALIASES,
    keywords: tables::words,
    finish: Some(finish_master),
    ..Family::EMPTY
};

const fn stencil(id: &'static str, held: &'static [MasterSpec]) -> StencilSpec {
    StencilSpec::closed(id, names::in_table(&tables::STENCIL_NAMES, id), &tree::BUSINESS_PROCESS, held)
}

/// The twelve stencils, smallest first in build order and in the order of the reference's Business Process folder in More Shapes. Each takes the catalogue's own Quick Shapes rule (the first
/// four shown masters that are not lines): the specs leave the reference's divider an owner's question (each spec's Q1).
static STENCILS: [StencilSpec; 12] = [
    stencil("compliance", &tables::COMPLIANCE),
    stencil("epc", &tables::EPC),
    stencil("fault-tree", &tables::FAULT_TREE),
    stencil("cause-effect", &tables::CAUSE_EFFECT),
    stencil("audit", &tables::AUDIT),
    stencil("it-service", &tables::IT_SERVICE),
    stencil("process-improvement", &tables::PROCESS_IMPROVEMENT),
    stencil("house-of-quality", &tables::HOUSE_OF_QUALITY),
    stencil("tqm", &tables::TQM),
    stencil("value-stream", &tables::VALUE_STREAM),
    stencil("work-flow-diagram", &tables::WORK_FLOW_DIAGRAM),
    StencilSpec::closed("drill-down", names::in_table(&tables::STENCIL_NAMES, "drill-down"), &tree::DRILL_DOWN, &tables::DRILL_DOWN),
];

/// The finisher's facts of a master of this family, by its identity (the table is in the order of the identities).
fn extra_of(spec: &MasterSpec) -> Option<&'static spec::Extra> {
    let table = &tables::EXTRAS;
    table.binary_search_by_key(&spec.identity, |e| e.identity).ok().and_then(|at| table.get(at))
}

/// The finisher of the family: what a master's shape holds besides the generic build ([`finish`]). Any other family's master is left as it is.
fn finish_master(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    if let Some(extra) = extra_of(spec) {
        finish::finish(spec, extra, units, shape);
    }
}

#[cfg(test)]
mod tests;
