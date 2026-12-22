//! Custom shapes: a `draw:custom-shape`'s
//! `draw:enhanced-geometry` read into `Geometry` sections, `User` rows for its modifiers and equations, `Control` rows for its handles,
//! `Connection` rows for its glue points, and the text block's cells.
//!
//! **Quantities with their formulas.** A coordinate of a path is in the view box's units. It is a plain number, or it names a modifier
//! or an equation, and then its cell is a formula that reads the `User` row (`Width*User.ODFEq0/21600`). Every quantity is a [`Q`]: its
//! value, worked out, and the ShapeSheet expression for it when it is not a plain number. An arc's end and middle points are worked out from
//! its own parameters with `ATAN2`, `SIN` and `COS` when any parameter is a formula, by doing the arithmetic on [`Q`]s, which carries the
//! expression along with the value; an expression past [`MOST_FORMULA`] characters is let go of and the cell holds its value alone.
//!
//! **Cost.** Every row and cell is charged to the item cap as it is made, every command group to the page's path budget, a path that makes
//! more subpaths or rows than a section holds (or a shape more handles than that) is `xml_too_complex`, and equations are bounded and
//! evaluated once each ([`super::equations`]). A quantity's expression is bounded, whether it came from a parameter or from arithmetic on
//! quantities: past [`MOST_FORMULA`] characters, or nested past the formula crate's limit in the cell that holds it, it is let go of and the
//! cell holds the value alone, so an arc costs a constant number of rows and cells and a close of a subpath that began at a long expression
//! does not parse it again. A formula cell is charged by the nodes of its parse (`cells::Forms`), not by its text; an equation's compiled
//! form is charged by the bytes it holds ([`equations::Compiled::bytes`]); and a parameter is compiled once and its text is charged, one item
//! for 64 bytes, when it is read ([`Ctx::charge`]), because an arc of no sweep reads its parameters and makes no row to pay for them. Nothing is made for a modifier that no formula names beyond the
//! one `User` row it is given.

use std::collections::{BTreeMap, BTreeSet};
use std::f64::consts::PI;
use super::Reader;
use super::cells::{self, round9};
use super::equations::{self, ByName, Compiled, Env, Eval};
use super::geometry::{Budget, ViewBox};
use super::names::{Attrs, Names, Ns};
use super::shapes::{Units, row};
use super::units;
use crate::error::OdgError;
struct Q {
    v: f64,
    e: Option<String>,
    err: Option<&'static str>,
}

impl Q {
    fn num(v: f64) -> Q {
    fn text(&self) -> String {
    fn add(&self, o: &Q) -> Q {
        Q::combine(self.v + o.v, &[self, o], || format!("({}+{})", self.text(), o.text()))
    }

    fn sub(&self, o: &Q) -> Q {
        Q::combine(self.v - o.v, &[self, o], || format!("({}-{})", self.text(), o.text()))
    }

    fn mul(&self, o: &Q) -> Q {
        Q::combine(self.v * o.v, &[self, o], || format!("({}*{})", self.text(), o.text()))
    }

    fn scaled(&self, k: f64) -> Q {
        self.mul(&Q::num(k))
    }

    fn sin(&self) -> Q {
        Q::combine(self.v.sin(), &[self], || format!("SIN({})", self.text()))
    }

    fn cos(&self) -> Q {
        Q::combine(self.v.cos(), &[self], || format!("COS({})", self.text()))
    }

    fn atan2(&self, x: &Q) -> Q {
    fn to_radians(&self) -> Q {
    fn neg(&self) -> Q {
        Q::combine(-self.v, &[self], || format!("(-{})", self.text()))
    }
}

/// A point of the geometry.
type Pt = (Q, Q);
/// What a geometry's quantities are worked out against.
struct Ctx<'a> {
    by_name: ByName<'a>,
    vb: ViewBox,
    stretch: (f64, f64),
    log: (f64, f64),
    has_fill: bool,
    has_stroke: bool,
    mods: Vec<f64>,
    values: Vec<Eval>,
    work: equations::Work,
    /// The modifiers any formula named, to the number of times each was named: the rows of those past `mods` are made.
    named_mods: BTreeSet<u32>,
    /// The bytes of the expressions compiled since the last charge ([`Ctx::charge`]).
    unpaid: usize,
}

impl Ctx<'_> {
    fn env(&self) -> Env<'_> {
    fn evaluate(&mut self, compiled: &[Compiled]) {
    fn param_strict(&mut self, token: &str) -> Option<Q> {
    fn param(&mut self, token: &str) -> Q {
    fn compile(&mut self, token: &str) -> Compiled {
    fn charge(&mut self, r: &mut Reader) -> Result<(), OdgError> {
        // (a long one was parsed again by every close of a subpath that began at it).
struct Space {
    w: f64,
    h: f64,
    u: Units,
    vb: ViewBox,
}

impl Space {
    fn size(&self, axis: Axis) -> f64 {
        if axis == Axis::X { self.w } else { self.h }
    }

    fn unit(&self, axis: Axis) -> Option<&'static str> {
        if axis == Axis::X { self.u.width } else { self.u.height }
    }

    fn word(axis: Axis) -> &'static str {
    fn share(&self, axis: Axis, v: f64) -> f64 {
    fn share_text(&self, axis: Axis, e: &str) -> String {
/// A subpath being built.
struct Sec {
    rows: Vec<RowOut>,
    start: Pt,
    no_fill: bool,
    no_line: bool,
}
struct Builder<'x, 'r, 'a> {
    r: &'x mut Reader<'r>,
    ctx: &'x mut Ctx<'a>,
    budget: &'x mut Budget,
    space: Space,
    done: Vec<Sec>,
    cur: Option<Sec>,
    /// Where the current set of subpaths begins in `done`, and the set's flags (`F`, `S`).
    set_from: usize,
    set_no_fill: bool,
    set_no_line: bool,
    pen: Pt,
}
enum PathFault {
        self.r.take_items(super::cost::SECTION)?;
        self.r.take_items(super::cost::ROW)?;
    fn line_to(&mut self, p: &Pt) -> Result<(), PathFault> {
    fn at(&self, p: &Pt) -> bool {
    /// about `c`: a line to its start (or a move, `jump`), then one `EllipticalArcTo` for each piece of at most half a turn.
    #[allow(clippy::too_many_arguments)]
    fn arc(&mut self, c: &Pt, rad: &Pt, start: &Q, sweep: &Q, jump: bool, from_pen: bool, ellipse: bool) -> Result<(), PathFault> {
        // An arc of no radius or no sweep makes no row, and no point of it is worked out unless a section begins at it: its expressions are
        // not built for nothing (340,000 such arcs of long parameters cost seconds the items never saw).
        let degenerate = rad.0.v.abs() < 1e-12 || rad.1.v.abs() < 1e-12 || sweep.v == 0.0 || sweep.err.is_some() || start.err.is_some();
        if jump {
            self.new_section(ray_point(c, rad, start))?;
        } else if !from_pen && !degenerate {
            self.ensure()?;
            let first = ray_point(c, rad, start);
            if !self.at(&first) {
                self.line_to(&first)?;
            }
        } else {
            self.ensure()?;
            let (end, mid) = (ray_point(c, rad, &end_angle), ray_point(c, rad, &mid_angle));
        if ellipse
    fn end_set(&mut self) -> Result<(), PathFault> {
    fn group(&mut self, command: char, args: &[Q]) -> Result<(), PathFault> {
                self.arc(&c, &rad, &t0.to_radians(), &sweep, command == 'U', false, command == 'U')?;
        self.arc(&c, &rad, &start, &sweep, matches!(command, 'B' | 'V'), false, false)
        self.arc(&c, &rad, &start, &p(3).to_radians(), false, true, false)
        self.arc(&c, &rad, &start, &Q::num(turn), false, true, false)
    fn clone_abs(&self) -> Q {
    let Some((geometry, dw, dh)) = super::preset::geometry_of(name, space.w, space.h, mods) else { return Ok(None) };
                r.take_items(super::cost::ROW)?;
                r.take_cells(cells_out.len())?;
                rows.push((ty, cells_out));
            }
        }
        r.take_items(super::cost::SECTION)?;
        out.push((rows, sub.fill == super::preset::FillMode::None, !sub.stroke));
#[allow(clippy::too_many_arguments)]
pub(crate) fn read<'t>(
    r: &mut Reader,
    names: &mut Names<'t>,
    eg: &'t El,
    space_of: (f64, f64, Units),
    pcx_budget: &mut Budget,
    has: (bool, bool),
    object_first: bool,
) -> Result<Custom, OdgError> {
    let (w, h, u) = space_of;
    let flag = |attrs: &mut Attrs<'_>, local: &str| attrs.peek(Ns::Draw, local).and_then(units::boolean).unwrap_or(false);
    (out.mirror_x, out.mirror_y) = (flag(&mut attrs, "mirror-horizontal"), flag(&mut attrs, "mirror-vertical"));
    if object_first && flag(&mut attrs, "text-path") {
        out.object = Some("fontwork");
        return Ok(out);
    if flag(&mut attrs, "extrusion") {
    let vb = match attrs.peek(Ns::Svg, "viewBox").map(super::geometry::view_box) {
            return Ok(out);
    let space = Space { w, h, u, vb };
    let mods = modifiers(r, attrs.peek(Ns::Draw, "modifiers"))?;
    match path {
        Some(text) => match path_sections(r, &mut ctx, pcx_budget, space, text) {
        r.take_items(super::cost::ROW)?;
                r.take_items(super::cost::SECTION_CELLS)?;
        r.take_items(super::cost::ROW)?;
    r.take_items(super::cost::ROW)?;
    r.take_items(super::cost::SECTION)?;
        r.take_items(super::cost::ROW)?;
        r.take_items(super::cost::ROW)?;
mod tests {
}

#[cfg(kani)]
mod kani_proofs;
