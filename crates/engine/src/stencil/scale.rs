//! The drawing scale a built-in master is drawn at (plan 0.2.6).
//!
//! A master carries a drawing scale of its own on its master page sheet (`PageScale` over `DrawingScale`), and a drop compares it with the page's by the range of eight
//! (`draw/drop_scale.rs`). Floor-plan, site and plant masters stand for real objects and are drawn to scale; plan symbols and drawing aids matter by their size on paper. **One
//! table per stencil** ([`StencilScale`], in `scale/table.rs`) says, for each unit variant, the scale the stencil's masters are drawn at, what it rests on ([`Grade`]), how a family's size of
//! a master reads ([`Basis`]), the masters that differ ([`MasterScale`]) and the sizes the tester measured on template pages ([`Measured`]). **The table is the single place to correct**: a
//! changed scale changes the scale a master is built at and, for a size on paper, its size in drawing units, with no edit of a family.
//!
//! * Our rule: a master whose stencil has a row is built at the row's scale, or at its own [`MasterScale`] where one is given; every other master is built at 1:1, as
//!   before. A master's stencil is the first part of its id (`walls-shell-structure.door`); a row also holds the stencils its `also` names (an older set of the same masters).
//! * Our rule: a family writes a master's size as its source gives it, and the row's [`Basis`] says how that reads. [`Basis::Paper`]: the size on the
//!   master's paper (a metric map master's M5, which the tester measured on a blank page at 1:1, where a scaled master was antiscaled); the build multiplies it by the scale's denominator,
//!   once, into the size in drawing units the master holds. [`Basis::Drawing`]: the size in drawing units already (a US sample's or a template drop's size, a master that sizes itself
//!   from its data). A drop then follows the range of eight, which never scales a second time within it.
//! * Our rule: a master with one identity (no US and metric size of its own) is one master in a drawing, whichever page it is dropped on first, so it takes
//!   the **metric** scale of its row on every page. A master with two sizes takes the scale of each size's units.
//! * Our rule: where no source gives a stencil's US scale, the US variant is built at the metric ratio, and the row grades it [`Grade::Unknown`]: a provisional
//!   choice, not an observation.
//! * Our rule: a drawing keeps the masters it holds. A drop of a master the drawing has reuses it, so a correction of the table reaches new drawings and
//!   masters a drawing does not hold yet, and never changes a saved drawing, its masters, its shapes or its units.
//! * Our rule, never crash: a scale that is not a finite number above 0 reads as 1:1, and a size in drawing units that would not be a finite number within
//!   [`crate::draw::MAX_COORD`] is the family's size as it is.
//!
//! **What a master's figure holds.** Shares of the box follow the size. A fixed length in a master's figure, its points or its rows is a length in **drawing units** of the master (a scaled
//! master holds every length at its own scale): a family writes a paper length as [`Ratio::drawing_of`] of it, and reads the master's size in drawing units from
//! [`MasterSpec::size_in`], never from `MasterSpec::width`. Text sizes and line weights are lengths on paper on every page and are not scaled.
//!
//! **What is not known** stays said: a row's `unknown` words, a measured size that no scale explains ([`Note::Unexplained`]) and the US scales no source gives.

#![allow(
    dead_code,
    reason = "the vocabulary the map and plan families of 0.2.6 are written in: a part of it is read when the family that needs it lands"
)]

use std::collections::HashMap;
use std::sync::LazyLock;

use diacraft_doc::{Cell, Sheet, Value};

use super::meta::Units;
use super::{MasterSpec, put};

mod table;

pub(crate) use table::TABLE;

/// Millimetres in an inch.
const MM_PER_INCH: f64 = 25.4;

/// A drawing scale: a length on paper and the length in drawing units it stands for, each held in inches with the unit it is shown in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Ratio {
    /// `PageScale`, in inches.
    pub paper: f64,
    /// `DrawingScale`, in inches.
    pub drawing: f64,
    /// The unit `PageScale` shows.
    pub paper_unit: &'static str,
    /// The unit `DrawingScale` shows.
    pub drawing_unit: &'static str,
}

impl Ratio {
    /// 1:1, an inch to an inch: what every master was drawn at before this table, and what a paper-sized symbol or drawing aid is.
    pub(crate) const ONE: Ratio = Ratio { paper: 1.0, drawing: 1.0, paper_unit: "IN", drawing_unit: "IN" };

    /// 1:`denominator` as a metric page writes it: `1000 / denominator` mm on paper to 1,000 mm (1:50 is 20 mm to 1,000 mm).
    pub(crate) const fn metric(denominator: f64) -> Ratio {
        Ratio { paper: 1000.0 / denominator / MM_PER_INCH, drawing: 1000.0 / MM_PER_INCH, paper_unit: "MM", drawing_unit: "MM" }
    }

    /// `inches` on paper to one foot: an architectural scale (1/4 in = 1 ft is 1:48, 1/8 in = 1 ft is 1:96).
    pub(crate) const fn per_foot(inches: f64) -> Ratio {
        Ratio { paper: inches, drawing: 12.0, paper_unit: "IN", drawing_unit: "FT" }
    }

    /// One inch on paper to `feet` feet: a civil engineering scale (1 in = 10 ft is 1:120).
    pub(crate) const fn inch_to_feet(feet: f64) -> Ratio {
        Ratio { paper: 1.0, drawing: feet * 12.0, paper_unit: "IN", drawing_unit: "FT" }
    }

    /// `paper` inches to `drawing` inches, both shown in inches.
    pub(crate) const fn inches(paper: f64, drawing: f64) -> Ratio {
        Ratio { paper, drawing, paper_unit: "IN", drawing_unit: "IN" }
    }

    /// The scale two measurements of one master give: `paper_mm` on paper (a drop beyond the range of eight on a blank page) to `drawing_mm` in drawing units (a drop within the range on a
    /// template page), shown in millimetres.
    pub(crate) const fn measured(paper_mm: f64, drawing_mm: f64) -> Ratio {
        Ratio { paper: paper_mm / MM_PER_INCH, drawing: drawing_mm / MM_PER_INCH, paper_unit: "MM", drawing_unit: "MM" }
    }

    /// Whether both lengths are finite numbers above 0, the only ratios a master is built at.
    pub(crate) fn is_usable(self) -> bool {
        let usable = |n: f64| n.is_finite() && n > 0.0;
        usable(self.paper) && usable(self.drawing) && usable(self.paper / self.drawing) && usable(self.drawing / self.paper)
    }

    /// The drawing scale *s*, `PageScale` over `DrawingScale` (1 for a ratio that is not usable).
    pub(crate) fn scale(self) -> f64 {
        if self.is_usable() { self.paper / self.drawing } else { 1.0 }
    }

    /// Drawing units to a unit on paper: the scale's denominator (1 for a ratio that is not usable).
    pub(crate) fn denominator(self) -> f64 {
        if self.is_usable() { self.drawing / self.paper } else { 1.0 }
    }

    /// Whether the ratio is 1:1 (or not usable, which reads as 1:1).
    pub(crate) fn is_one(self) -> bool {
        (self.denominator() - 1.0).abs() <= 1.0e-12
    }

    /// The length in drawing units that `paper` inches on the master's paper stand for: what a family writes for a fixed length of a scaled master's figure. `paper` itself when the result
    /// would not be a finite number within [`crate::draw::MAX_COORD`].
    pub(crate) fn drawing_of(self, paper: f64) -> f64 {
        let drawing = paper * self.denominator();
        if drawing.is_finite() && drawing.abs() <= crate::draw::MAX_COORD { drawing } else { paper }
    }

    /// The scale as people write it, `1:100`, with up to three decimals of a denominator that is no whole number (`1:127.914`), and `n:1` for a page drawn larger than life.
    pub(crate) fn words(self) -> String {
        let d = self.denominator();
        let tidy = |n: f64| {
            let text = format!("{n:.3}");
            text.trim_end_matches('0').trim_end_matches('.').to_owned()
        };
        if d >= 1.0 { format!("1:{}", tidy(d)) } else { format!("{}:1", tidy(1.0 / d)) }
    }
}

/// What a scale or a size in the table rests on, strongest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Grade {
    /// Drops on template pages (Part 3 and the supplemental checks) that this scale reproduces with the master's blank-page size.
    Measured,
    /// The stencil's own size lists or rows stand in this ratio to the dropped sizes.
    Lists,
    /// A public sample drawing's copy of the stencil's masters holds this scale.
    Sample,
    /// The dropped sizes times the ratio give believable real sizes (low confidence).
    Plausible,
    /// A project rule of the specification (the provisional symbol scales, the drawing aids at 1:1).
    Rule,
    /// No source gives it: DiaCraft's provisional choice (and the like), said as `unknown`.
    Unknown,
}

impl Grade {
    /// The word a listing and a report use.
    pub(crate) fn word(self) -> &'static str {
        match self {
            Grade::Measured => "measured",
            Grade::Lists => "lists",
            Grade::Sample => "sample",
            Grade::Plausible => "plausible",
            Grade::Rule => "rule",
            Grade::Unknown => "unknown",
        }
    }
}

/// How a family's size of a master reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Basis {
    /// The size on the master's paper: the build multiplies it by the scale's denominator.
    Paper,
    /// The size in drawing units at the master's scale: the build keeps it.
    Drawing,
}

/// The scale of one unit variant, what it rests on and how a size reads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct UnitScale {
    pub ratio: Ratio,
    pub basis: Basis,
    pub grade: Grade,
    /// What the scale rests on, in plain words (a string is data that ships: no requirement id or file name of the specifications, which the export refuses).
    pub source: &'static str,
}

impl UnitScale {
    /// A scale whose masters' sizes are sizes on paper.
    pub(crate) const fn paper(ratio: Ratio, grade: Grade, source: &'static str) -> UnitScale {
        UnitScale { ratio, basis: Basis::Paper, grade, source }
    }

    /// A scale whose masters' sizes are in drawing units.
    pub(crate) const fn drawing(ratio: Ratio, grade: Grade, source: &'static str) -> UnitScale {
        UnitScale { ratio, basis: Basis::Drawing, grade, source }
    }

    /// 1:1, a size on paper and in drawing units alike.
    pub(crate) const fn one(grade: Grade, source: &'static str) -> UnitScale {
        UnitScale { ratio: Ratio::ONE, basis: Basis::Drawing, grade, source }
    }
}

/// What kind of masters a stencil holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    /// Floor-plan, site and plant masters drawn to scale: real objects.
    Plan,
    /// Plan symbols whose size on paper matters.
    Symbols,
    /// Map pieces, used at 1:1.
    Map,
    /// Drawing aids (callouts, dimensions, title blocks), paper-sized.
    Aids,
    /// Rack equipment drawn to scale.
    Rack,
    /// Mechanical assembly parts.
    Assembly,
}

/// A master whose scale differs from its stencil's, or whose size the table says, by its id within the stencil (`door`, `room-measure`: compared as a lookup compares, letter case aside and a
/// hyphen as an underscore).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct MasterScale {
    pub master: &'static str,
    /// The metric scale, `None` for the stencil's.
    pub metric: Option<UnitScale>,
    /// The US scale, `None` for the stencil's.
    pub us: Option<UnitScale>,
    /// The metric size the master is built at, in the basis of its scale, in millimetres, where the table says it (a master whose blank-page drop is not its size on paper).
    pub metric_size: Option<Extent>,
    /// The US size, in the basis of its scale, in millimetres, where a source gives it (a template drop).
    pub us_size: Option<Extent>,
}

impl MasterScale {
    /// A master that is as its stencil says: the base of a row.
    pub(crate) const fn of(master: &'static str) -> MasterScale {
        MasterScale { master, metric: None, us: None, metric_size: None, us_size: None }
    }

    /// The master at its own metric scale.
    pub(crate) const fn metric(self, scale: UnitScale) -> MasterScale {
        MasterScale { metric: Some(scale), ..self }
    }

    /// The master at its own US scale.
    pub(crate) const fn us(self, scale: UnitScale) -> MasterScale {
        MasterScale { us: Some(scale), ..self }
    }

    /// The metric size the master is built at, in millimetres.
    pub(crate) const fn metric_size(self, size: Extent) -> MasterScale {
        MasterScale { metric_size: Some(size), ..self }
    }

    /// The US size the master is built at, in millimetres.
    pub(crate) const fn us_size(self, size: Extent) -> MasterScale {
        MasterScale { us_size: Some(size), ..self }
    }
}

/// A size a source gives, in millimetres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Extent {
    /// A box, width by height.
    Box(f64, f64),
    /// A one-dimensional shape, its ends this far apart.
    Line(f64),
    /// The width alone.
    Width(f64),
}

impl Extent {
    /// The lengths the extent gives, in millimetres, as `(width, height)`; `None` where it gives none.
    pub(crate) fn sides(self) -> (Option<f64>, Option<f64>) {
        match self {
            Extent::Box(w, h) => (Some(w), Some(h)),
            Extent::Line(l) | Extent::Width(l) => (Some(l), None),
        }
    }

    /// The extent with each length times `k`.
    pub(crate) fn times(self, k: f64) -> Extent {
        match self {
            Extent::Box(w, h) => Extent::Box(w * k, h * k),
            Extent::Line(l) => Extent::Line(l * k),
            Extent::Width(w) => Extent::Width(w * k),
        }
    }
}

/// The page a measured drop was made on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Page {
    /// The tester's blank metric drawing at 1:1, with no template: the blank-page sizes of the per-stencil specs' M5.
    Blank,
    /// The page of a built-in template (the id) of the measured unit variant, its first page.
    Template(&'static str),
}

/// What a measured size says beyond itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Note {
    /// A drop the scale explains.
    Plain,
    /// A master that sizes itself from its data stopped at a least size of its data on a page beyond the range: DiaCraft's master does not copy that state.
    LeastSize,
    /// No scale explains the size (the US Telephone on the crime-scene page, the Power connection on the control-logic page): kept as the context's, and open.
    Unexplained,
}

/// A size the tester measured on a page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Measured {
    /// The master, by its id within the stencil.
    pub master: &'static str,
    pub units: Units,
    pub page: Page,
    /// The page's scale denominator as the source writes it: checked against the template's own page.
    pub denominator: f64,
    /// The instance's size in drawing units, in millimetres.
    pub extent: Extent,
    pub note: Note,
}

impl Measured {
    /// A plain measurement.
    pub(crate) const fn at(master: &'static str, units: Units, page: Page, denominator: f64, extent: Extent) -> Measured {
        Measured { master, units, page, denominator, extent, note: Note::Plain }
    }

    /// The measurement with its note.
    pub(crate) const fn noted(self, note: Note) -> Measured {
        Measured { note, ..self }
    }
}

/// One stencil's scales: the table's row.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StencilScale {
    /// The stencil's id.
    pub stencil: &'static str,
    /// Other stencils whose masters the row holds for (an older set of the same masters, by its own id).
    pub also: &'static [&'static str],
    pub kind: Kind,
    pub metric: UnitScale,
    pub us: UnitScale,
    /// The masters that differ.
    pub masters: &'static [MasterScale],
    /// The sizes measured on pages.
    pub measured: &'static [Measured],
    /// What no source says yet, in words.
    pub unknown: &'static [&'static str],
}

impl StencilScale {
    /// The scale of `units`.
    pub(crate) fn of_units(&self, units: Units) -> UnitScale {
        match units {
            Units::Metric => self.metric,
            Units::Us => self.us,
        }
    }

    /// The row's entry for the master `local` (its id within the stencil).
    pub(crate) fn master(&self, local: &str) -> Option<&'static MasterScale> {
        let masters: &'static [MasterScale] = self.masters;
        masters.iter().find(|m| same_key(m.master, local))
    }
}

/// Whether two keys compare as a lookup compares them: ASCII letter case aside, a hyphen and a space as an underscore. Allocates nothing.
pub(crate) fn same_key(a: &str, b: &str) -> bool {
    let fold = |c: u8| match c {
        b'-' | b' ' => b'_',
        other => other.to_ascii_lowercase(),
    };
    a.len() == b.len() && a.bytes().map(fold).eq(b.bytes().map(fold))
}

/// The stencil part and the master part of a master's id: `walls-shell-structure.door` is (`walls-shell-structure`, `door`). A specification's form with a slash
/// (`walls-shell-structure/door`) splits the same way. `None` for an id with neither.
pub(crate) fn split_id(id: &str) -> Option<(&str, &str)> {
    id.split_once(['.', '/'])
}

/// A table and its index by stencil id.
pub(crate) struct Tables {
    rows: &'static [StencilScale],
    index: HashMap<&'static str, &'static StencilScale>,
}

impl Tables {
    /// The index of `rows`: each stencil id and each `also` id to its row, the first row of an id.
    pub(crate) fn new(rows: &'static [StencilScale]) -> Tables {
        let mut index = HashMap::with_capacity(rows.len());
        for row in rows {
            for id in std::iter::once(row.stencil).chain(row.also.iter().copied()) {
                index.entry(id).or_insert(row);
            }
        }
        Tables { rows, index }
    }

    /// The rows, in the table's order.
    pub(crate) fn rows(&self) -> &'static [StencilScale] {
        self.rows
    }

    /// The row of the stencil `id`.
    pub(crate) fn row(&self, id: &str) -> Option<&'static StencilScale> {
        self.index.get(id).copied()
    }

    /// The row and the master entry of the master `id`.
    pub(crate) fn of_master(&self, id: &str) -> Option<(&'static StencilScale, Option<&'static MasterScale>)> {
        let (stencil, local) = split_id(id)?;
        let row = self.row(stencil)?;
        Some((row, row.master(local)))
    }
}

/// The table the calling thread's builds read: the shipped one, or the one a test installed ([`install`]).
pub(crate) fn current() -> &'static Tables {
    #[cfg(feature = "test-support")]
    if let Some(installed) = INSTALLED.with(std::cell::Cell::get) {
        return installed;
    }
    shipped()
}

/// The table DiaCraft ships.
pub(crate) fn shipped() -> &'static Tables {
    static SHIPPED: LazyLock<Tables> = LazyLock::new(|| Tables::new(TABLE));
    &SHIPPED
}

/// The scale a master is built at for a page of `units`, what it rests on and how its size reads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Found {
    pub scale: UnitScale,
    /// The units whose scale it is (metric for a master with one identity).
    pub units: Units,
    /// The size the table gives the master, in millimetres in the basis of its scale.
    pub size: Option<Extent>,
}

/// The scale `spec` is built at for a page of `units`: its own where the table gives one, else its stencil's; `None` for a master whose stencil has no row (1:1, as before).
pub(crate) fn of(spec: &MasterSpec, units: Units) -> Option<Found> {
    let (row, own) = current().of_master(spec.id)?;
    // A master with one identity is one master in a drawing: it takes the metric scale on every page.
    let units = if spec.has_unit_sizes() { units } else { Units::Metric };
    let (scale, size) = match units {
        Units::Metric => (own.and_then(|m| m.metric).unwrap_or(row.metric), own.and_then(|m| m.metric_size)),
        Units::Us => (own.and_then(|m| m.us).unwrap_or(row.us), own.and_then(|m| m.us_size)),
    };
    Some(Found { scale, units, size })
}

impl MasterSpec {
    /// The drawing scale this master is built at for a page of `units`: 1:1 for a master no row of the table holds, and for one whose scale is not usable or would make
    /// its size in drawing units no usable number.
    pub(crate) fn master_scale(&self, units: Units) -> Ratio {
        of(self, units).map_or(Ratio::ONE, |found| built(self, units, found).0)
    }

    /// The size this master has on its own paper, in inches, for a page of `units`: its size in drawing units times its scale. What the catalogue's limits of a master's size read.
    pub(crate) fn size_on_paper(&self, units: Units) -> (f64, f64) {
        let (width, height) = self.size_in(units);
        let s = self.master_scale(units).scale();
        (width * s, height * s)
    }
}

/// `declared`, the size a family gives `spec` for a page of `units` (inches), as the master holds it in drawing units: times the denominator of its scale for a size on paper,
/// as it is for a size in drawing units or a master no row holds. The declared size where the result would not be a finite number within [`crate::draw::MAX_COORD`].
pub(crate) fn drawing_size(spec: &MasterSpec, units: Units, declared: (f64, f64)) -> (f64, f64) {
    match of(spec, units) {
        Some(found) => built_size(found, declared).unwrap_or(declared),
        None => declared,
    }
}

/// The size in drawing units of a master whose family declares `declared` and whose table entry is `found`: `None` where the scale changes nothing (a size in drawing units, 1:1, a scale that is
/// not usable) and where the result would not be a finite number within [`crate::draw::MAX_COORD`].
fn built_size(found: Found, declared: (f64, f64)) -> Option<(f64, f64)> {
    let ratio = found.scale.ratio;
    if found.scale.basis != Basis::Paper || !ratio.is_usable() || ratio.is_one() {
        return None;
    }
    let k = ratio.denominator();
    let fits = |n: f64| n.is_finite() && n.abs() <= crate::draw::MAX_COORD;
    let (width, height) = (declared.0 * k, declared.1 * k);
    (fits(width) && fits(height)).then_some((width, height))
}

/// The scale `spec` is built at for `units` with its table entry `found`, and whether the build changes its declared size: the table's ratio; 1:1 where the ratio is not usable, or where a
/// size on paper would make a size in drawing units that is no usable number, so that the scale and the size always agree.
fn built(spec: &MasterSpec, units: Units, found: Found) -> (Ratio, bool) {
    let ratio = found.scale.ratio;
    if !ratio.is_usable() {
        return (Ratio::ONE, false);
    }
    if found.scale.basis == Basis::Paper && !ratio.is_one() {
        return match built_size(found, spec.declared_size_in(units)) {
            Some(_) => (ratio, true),
            None => (Ratio::ONE, false),
        };
    }
    (ratio, false)
}

/// Whether the build changes the size `spec` declares for `units` (a size on paper of a scaled master): its cells are then written with all their digits and its formulas worked out again.
pub(crate) fn rescales(spec: &MasterSpec, units: Units) -> bool {
    of(spec, units).is_some_and(|found| built(spec, units, found).1)
}

/// A length cell of a scale, with all its digits and the unit it shows.
fn scale_cell(inches: f64, unit: &'static str) -> Cell {
    Cell::constant(Value::from_number(inches).unwrap_or_else(|| Value::from_text("1"))).with_unit(unit)
}

/// Writes the master page sheet's `PageScale` and `DrawingScale` for `spec` on a page of `units`: the table's scale. → whether it wrote them; `false` for a master no row holds, whose
/// page sheet the build writes at 1:1 as before.
pub(crate) fn put_page_scale(spec: &MasterSpec, units: Units, page_sheet: &mut Sheet) -> bool {
    let Some(found) = of(spec, units) else { return false };
    let (ratio, _) = built(spec, units, found);
    put(&mut page_sheet.cells, "PageScale", scale_cell(ratio.paper, ratio.paper_unit));
    put(&mut page_sheet.cells, "DrawingScale", scale_cell(ratio.drawing, ratio.drawing_unit));
    true
}

#[cfg(feature = "test-support")]
thread_local! {
    static INSTALLED: std::cell::Cell<Option<&'static Tables>> = const { std::cell::Cell::new(None) };
}

/// For as long as it lives, the calling thread's builds read the table it was made with in place of the shipped one ([`install`]). Not `Send`: it is the thread's.
#[cfg(feature = "test-support")]
pub struct Installed {
    previous: Option<&'static Tables>,
    _thread: std::marker::PhantomData<*const ()>,
}

#[cfg(feature = "test-support")]
impl Drop for Installed {
    fn drop(&mut self) {
        INSTALLED.with(|c| c.set(self.previous));
    }
}

/// Makes the calling thread's builds read `rows` in place of the shipped table: a test's correction of the table. Leaks the index it makes: a test makes a few.
#[cfg(feature = "test-support")]
#[must_use]
pub(crate) fn install(rows: &'static [StencilScale]) -> Installed {
    let tables: &'static Tables = Box::leak(Box::new(Tables::new(rows)));
    Installed { previous: INSTALLED.with(|c| c.replace(Some(tables))), _thread: std::marker::PhantomData }
}

#[cfg(test)]
mod tests;
