//! **The Schedule stencils** (0.2.6): Calendar Shapes, Gantt Chart Shapes, PERT Chart Shapes and Timeline Shapes, 94 masters in four new stencils of the Schedule category, series
//! 700 to 703, closed in a new session. The masters follow `/{calendar-shapes,gantt-chart-shapes,pert-chart-shapes,timeline-shapes}.md`, drawn by DiaCraft from the words
//! of those descriptions (M18): nothing is traced from another application's drawing, and the 32 calendar pictures are DiaCraft's own drawings in code.
//!
//! * [`FAMILY`] is the registration of the family: the stencils, names, series, what is known of each master, the search words and the finisher.
//! * [`facts`] and [`extra`] hold what each spec records of each master, [`masters`] the descriptors and the catalogue: all three are written by a generator from the specs.
//! * [`build`] is the finisher: it draws a master with the General batch's pen (`family_general::figure`) and the drawing of its stencil, and gives it its words, text format, style,
//!   kind cells and hidden Shape Data.
//! * The drawings are our own: [`calendar`] (the calendars and events), [`art`] (the 32 day marks), [`gantt`], [`pert`] and [`timeline`].
//! * What a drop of a calendar, a Gantt chart frame or a timeline builds is the engine's schedule commands (`crate::schedule`), which the drop calls in the same undo step.
//!
//! * Our rule, after a change: every master has the one metric size its spec records and one identity; a drop on a US page takes the metric size until a tester reads the US
//!   file (each spec's Q1).
//! * Our rule: a stencil's Quick Shapes are the masters the reference shows above its divider, in the reference's order (S-R1).
//! * **SCH-1D-1** (ours): a timeline is one one-dimensional shape that draws its own bar; the reference's members (its date labels and interim marks) are shapes the configure command places
//!   beside it, which follow it by formula. DiaCraft makes no one-dimensional group (a `.odg` file holds none).

mod art;
mod build;
mod calendar;
mod extra;
mod facts;
mod gantt;
mod masters;
mod pert;
mod spec;
mod timeline;

use diacraft_doc::Shape;

use super::family::Family;
use super::family_general::figure::Facts;
use super::{ConnectorLook, LineEnd, MasterSpec, More, Outline, StencilSpec, Units, names, tree};
use spec::Extra;

/// A master that wears nothing of the generic dress: the finisher writes what it holds.
static PLAIN: More = More { dress: None, hidden: false, brings: &[] };

/// A master the stencil does not show (a part a command builds), with no Shape Data.
static HIDDEN: More = More { dress: None, hidden: true, brings: &[] };

/// The placeholder outline of a figure, which the finisher draws over.
const FIGURE: Outline = Outline::Polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);

/// A line that draws its own figure, whose ends glue as a connector's do and which is not routed.
const LINE: Outline = Outline::Fixed1D { look: ConnectorLook::plain(LineEnd::None, LineEnd::None), paths: &[] };

/// The Dynamic connector of the four stencils: DiaCraft's routed connector, with no line end on drop (M18).
const CONNECTOR: Outline = Outline::Connector(ConnectorLook { weight_pt: Some(0.75), ..ConnectorLook::plain(LineEnd::None, LineEnd::None) });

/// The stencils' display names, in the order of the specs.
const STENCIL_NAMES: [(&str, &str); 4] =
    [("calendar", "Calendar Shapes"), ("gantt", "Gantt Chart Shapes"), ("pert", "PERT Chart Shapes"), ("timeline", "Timeline Shapes")];

/// The series of the four stencils: the first of the band 700 to 719 (`` brief).
const SERIES: [(&str, u16); 4] = [("calendar", 700), ("gantt", 701), ("pert", 702), ("timeline", 703)];

const fn stencil(id: &'static str, held: &'static [MasterSpec]) -> StencilSpec {
    StencilSpec::closed(id, names::in_table(&STENCIL_NAMES, id), &tree::SCHEDULE, held)
}

/// The four stencils, each with the Quick Shapes its spec names.
static STENCILS: [StencilSpec; 4] = [
    stencil("calendar", &masters::CALENDAR).quick(&masters::CALENDAR_QUICK),
    stencil("gantt", &masters::GANTT).quick(&masters::GANTT_QUICK),
    stencil("pert", &masters::PERT).quick(&masters::PERT_QUICK),
    stencil("timeline", &masters::TIMELINE).quick(&masters::TIMELINE_QUICK),
];

/// A drawing function of a stencil: draws the master `facts` names on the pen.
type Draw = fn(&'static Facts, &'static Extra, &mut build::Figure);

/// The facts, the extra fields and the drawing of each stencil, by series.
static TABLES: [(u16, &[Facts], &[Extra], Draw); 4] = [
    (700, &facts::CALENDAR, &extra::CALENDAR, calendar::draw),
    (701, &facts::GANTT, &extra::GANTT, gantt::draw),
    (702, &facts::PERT, &extra::PERT, pert::draw),
    (703, &facts::TIMELINE, &extra::TIMELINE, timeline::draw),
];

/// What the specs record of the master `spec` describes, and the drawing of its stencil; `None` for any other family's master.
fn entry_of(spec: &MasterSpec) -> Option<(&'static Facts, &'static Extra, Draw)> {
    let (series, at) = spec.identity;
    let (_, facts, extra, draw) = TABLES.iter().find(|(s, ..)| *s == series)?;
    let place = usize::from(at.checked_sub(1)?);
    let found = facts.get(place).filter(|f| f.id == spec.id)?;
    Some((found, extra.get(place)?, *draw))
}

/// The finisher of the family: what a master's shape holds besides the generic build ([`build`]).
fn finish(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    if let Some((facts, extra, draw)) = entry_of(spec) {
        build::finish(spec, facts, extra, draw, units, shape);
    }
}

/// The search words DiaCraft adds to a master of this family (field M1), by its id.
fn keywords(id: &str) -> &'static str {
    masters::WORDS.iter().find(|(known, _)| *known == id).map_or("", |(_, words)| words)
}

/// The registration of the family: its stencils follow the earlier ones in More Shapes, under Schedule.
pub(super) static FAMILY: Family = Family {
    stencils: &STENCILS,
    stencil_names: &STENCIL_NAMES,
    master_names: &masters::NAMES,
    series: &SERIES,
    catalog: &masters::CATALOG,
    keywords,
    finish: Some(finish),
    ..Family::EMPTY
};

#[cfg(test)]
mod tests;
