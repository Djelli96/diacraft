//! The figures of the UML, database and notation masters: **DiaCraft's own geometry**, written from the words each spec gives of the look (M18) and nothing else. The notations
//! are public (UML 2.5.1, Chen's, the crow's foot, IDEF1X, Gane and Sarson's, Yourdon and Coad's data flows); nothing is traced from, or measured on, another application's drawing.
//!
//! The finisher ([`finish`]) puts on a master's shape what the specs record and the dress does not write: its outline, its connection points and control handles (B02's builder,
//! `family_general/figure.rs`), its protection cells, its `User` rows with the value each holds, how its menu rows show (a flyout item, a divider above), its text block, its rounding and its
//! layout cells.
//!
//! * Our rule: a fixed length of a figure (a header's height, a tab, a fold, the depth of a node, a lifeline's stem) is written in millimetres on the master's paper times the
//!   factor of the page's drop scale; a share of the box follows the box.
//! * Our rule: a `User` row the specs record is written with the kind its value has: a number, a length (`mm` read as millimetres, `deg` as degrees), a boolean
//!   (`TRUE`, `FALSE`), a formula (`RGB(..)`) or a string.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, RowKey, Shape, Value};

use super::facts::{FACTS, LOOKS};
use super::look::{Look, Structure};
use crate::stencil::family_general::figure::{self, E, Facts, Path, Pen, f, h, mm, w};
use crate::stencil::meta::Units;
use crate::stencil::{MasterSpec, Outline, number_text};

/// The placeholder outline of a figure: the family's finisher writes the geometry.
pub(in crate::stencil) const FIGURE: Outline = Outline::Polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);

/// The facts and the look of the master `id`, if the family holds it.
pub(super) fn of(id: &str) -> Option<(&'static Facts, &'static Look)> {
    let at = FACTS.iter().position(|f| f.id == id)?;
    Some((FACTS.get(at)?, LOOKS.get(at)?))
}

/// What a figure is: the outline a family of masters shares.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Fig {
    /// Nothing of its own: a group whose parts draw it (UML Class's three classifiers, `uml_class`).
    Parts,
    /// A rectangle.
    Rect,
    /// A rectangle whose corners the `Rounding` cell rounds.
    Rounded,
    /// The ellipse that fills the box.
    Ellipse,
    /// A filled disc (an initial node).
    Disc,
    /// A disc inside a ring (a final node).
    Bullseye,
    /// A diamond with its corners at the middles of the sides.
    Diamond,
    /// A filled diamond (Composite).
    FilledDiamond,
    /// A filled bar (a fork or a join).
    Bar,
    /// A rectangle with its top right corner folded (a note).
    Note,
    /// A body with a tab on the left of its top edge (a package).
    Package,
    /// Text alone: an unpainted box.
    Text,
    /// A line across the middle of the box (a separator of a list).
    Level,
    /// A line up the middle of the box.
    Upright,
    /// A rectangle with a band of `mm` at the top under a line (a classifier's header, an entity's).
    Header(f64),
    /// A rectangle with a heading strip of `mm` at the left under a line (a horizontal lane).
    LeftStrip(f64),
    /// An unfilled frame with a pentagon tag at its top left (a combined fragment, a diagram frame).
    Tagged,
    /// An unfilled box whose top edge is a dashed line (an interaction operand).
    Operand,
    /// A head with a dashed stem below it (a lifeline), and a stick figure when `actor` holds.
    Lifeline { actor: bool },
    /// A stick figure filling the box, its name under it.
    Stick,
    /// A rectangle with the component mark at its top right.
    Component,
    /// A rectangle with a small page at its top right (an artifact).
    Artifact,
    /// A box drawn in depth (a node).
    Node,
    /// A stem from a square foot to a ball (provided) or a socket (required).
    Interface { ball: bool },
    /// Chen's entity: a rectangle, with a second just inside it while `User.Weak` holds and a diamond inscribed in it while `User.Composite` does.
    ChenEntity,
    /// Chen's attribute: an oval, with a second just inside it while `User.Multivalue` holds, dotted while `User.Derived` does and its name underlined while `User.PrimaryKey`
    /// does.
    ChenAttribute,
    /// Chen's relationship: a diamond, with a second just inside it while `User.Identifying` holds.
    ChenRelationship,
    /// Two ellipses, one just inside the other.
    DoubleEllipse,
    /// A circle over a bar (a category).
    Category,
    /// Lines along the top and the bottom of the box (a data store).
    TwoLines,
    /// A box open at its right end (Gane and Sarson's data store).
    OpenBox,
    /// A circle with a bar across its middle.
    CircleBar,
    /// A circle a little inside its box with a cap at its top.
    Capped,
    /// A rectangle divided by a line at a share of its height from the bottom.
    Divided(f64),
    /// A state: a rounded rectangle whose `Rounding` cell rounds it (never below 3 mm), with a line under its name compartment (`mm` tall).
    State(f64),
}

/// The figure of each two-dimensional master, by id.
fn fig_of(id: &str) -> Fig {
    let tail = id.split_once('.').map_or(id, |(_, t)| t);
    match id {
        "uml-class.class" | "uml-class.interface" | "uml-class.enumeration" => Fig::Parts,
        "uml-database.entity" => Fig::Header(11.0785),
        "crows-foot.entity" | "crows-foot.entity-with-attributes" | "idef1x.entity" => Fig::Header(10.0),
        "uml-class.member"
        | "uml-database.primary-key-attribute"
        | "uml-database.attribute"
        | "crows-foot.attribute"
        | "crows-foot.primary-key-attribute"
        | "idef1x.primary-key-attribute"
        | "idef1x.attribute"
        | "entity-relationship.watermark-title"
        | "entity-relationship.tracking-text"
        | "uml-activity.swimlane-list"
        | "uml-activity.phase-list" => Fig::Text,
        "uml-class.separator" | "uml-activity.separator-vertical" => Fig::Level,
        "uml-activity.separator" => Fig::Upright,
        "uml-class.package" | "uml-component.package" | "uml-deployment.package" | "uml-class.package-collapsed" => Fig::Package,
        "uml-class.composite" | "uml-component.composite" | "uml-deployment.composite" => Fig::FilledDiamond,
        "uml-sequence.lifeline" => Fig::Lifeline { actor: false },
        "uml-sequence.actor-lifeline" => Fig::Lifeline { actor: true },
        "uml-sequence.loop-fragment"
        | "uml-sequence.optional-fragment"
        | "uml-sequence.alternative-fragment"
        | "uml-sequence.other-fragment"
        | "uml-deployment.diagram-overview"
        | "uml-communication.diagram-overview" => Fig::Tagged,
        "uml-sequence.interaction-operand" => Fig::Operand,
        "uml-usecase.actor" | "uml-communication.actor" => Fig::Stick,
        "uml-usecase.use-case"
        | "data-flow.data-process"
        | "data-flow.state"
        | "data-flow.oval-process"
        | "data-flow.oval-process-offset"
        | "yourdon-coad.data-process" => Fig::Ellipse,
        "uml-usecase.subject" | "uml-activity.cff-container" | "uml-activity.swimlane-vertical" => Fig::Header(10.0),
        "uml-activity.swimlane" => Fig::LeftStrip(10.0),
        "uml-activity.initial-node" | "uml-state.initial-state" => Fig::Disc,
        "uml-activity.final-node" | "uml-state.final-state" => Fig::Bullseye,
        "uml-activity.decision" | "uml-activity.merge-node" | "uml-state.choice" | "data-flow.entity-relationship" => Fig::Diamond,
        "uml-activity.fork-node" | "uml-activity.join-node" => Fig::Bar,
        "uml-activity.action" | "gane-sarson.process" => Fig::Rounded,
        "uml-state.state" | "uml-state.submachine-state" | "uml-state.state-with-internal-behavior" => Fig::State(7.9),
        "uml-state.composite-state" => Fig::State(8.0),
        "uml-component.component" | "uml-deployment.component" | "uml-deployment.component-instance" => Fig::Component,
        "uml-component.provided-interface" | "uml-deployment.provided-interface" => Fig::Interface { ball: true },
        "uml-component.required-interface" | "uml-deployment.required-interface" => Fig::Interface { ball: false },
        "uml-deployment.node" | "uml-deployment.node-instance" => Fig::Node,
        "uml-deployment.artifact" | "uml-deployment.artifact-instance" => Fig::Artifact,
        "chen.entity" | "chen.weak-entity" | "chen.associative-entity" => Fig::ChenEntity,
        "chen.attribute" | "chen.key-attribute" | "chen.multivalued-attribute" | "chen.derived-attribute" => Fig::ChenAttribute,
        "chen.relationship" | "chen.identifying-relationship" => Fig::ChenRelationship,
        "data-flow.multiple-process" | "data-flow.stop-state" | "data-flow.multi-state" | "data-flow.start-state" => Fig::DoubleEllipse,
        "entity-relationship.entity"
        | "entity-relationship.view"
        | "object-relational.entity"
        | "object-relational.view"
        | "object-relational.type" => Fig::Header(3.5),
        "entity-relationship.category" | "object-relational.category" => Fig::Category,
        "data-flow.data-store" | "yourdon-coad.data-store" => Fig::TwoLines,
        "gane-sarson.data-store" => Fig::OpenBox,
        "data-flow.stop-state-2" => Fig::CircleBar,
        "data-flow.object" => Fig::Capped,
        "data-flow.entity-2" => Fig::Divided(0.682),
        "yourdon-coad.external-entity-with-id" => Fig::Divided(0.7),
        _ if tail == "note" => Fig::Note,
        _ => Fig::Rect,
    }
}

const RECT: [(f64, f64); 4] = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];

/// `Height` less `length` millimetres of the master's paper.
fn below_top(length: f64) -> E {
    f(format!("Height-{}", mm(length)))
}

fn rect() -> Path {
    Path::shares(&RECT)
}

/// A rectangle whose corners are quarter circles of `radius` (a formula of the shape: its `Rounding` cell), which give way to a box smaller than two of them.
fn rounded(radius: &str) -> Path {
    let r = format!("MIN({radius},MIN(Width,Height)*0.5)");
    // The middle of a quarter circle is (1 - sqrt(1/2)) radii in from its corner on each axis.
    let inset = format!("({r})*0.292893218813452");
    let at = |x: String, y: String| (f(x), f(y));
    let (x0, y0) = at(r.clone(), "0".to_owned());
    Path::from(x0, y0)
        .line(f(format!("Width-{r}")), E::N(0.0))
        .arc(at("Width".to_owned(), r.clone()), at(format!("Width-{inset}"), inset.clone()), E::N(1.0))
        .line(w(1.0), f(format!("Height-{r}")))
        .arc(at(format!("Width-{r}"), "Height".to_owned()), at(format!("Width-{inset}"), format!("Height-{inset}")), E::N(1.0))
        .line(f(r.clone()), h(1.0))
        .arc(at("0".to_owned(), format!("Height-{r}")), at(inset.clone(), format!("Height-{inset}")), E::N(1.0))
        .line(E::N(0.0), f(r.clone()))
        .arc(at(r, "0".to_owned()), at(inset.clone(), inset), E::N(1.0))
}

/// A level line from (`x0`, `y`) to (`x1`, `y`), stroked only.
fn level(x0: E, x1: E, y: E) -> Path {
    Path::from(x0, y.clone()).line(x1, y).open()
}

fn diamond(inset: f64) -> Path {
    Path::polygon(vec![(w(0.5), h(inset)), (w(1.0 - inset), h(0.5)), (w(0.5), h(1.0 - inset)), (w(inset), h(0.5))])
}

/// The ellipse inside the box, `inset` of each side in.
fn ellipse(inset: f64) -> Path {
    Path::ellipse((w(0.5), h(0.5)), w(0.5 - inset), h(0.5 - inset))
}

/// A pentagon tag at the top left of a frame: 20 mm wide and 6 mm tall, its right side cut at a slant.
fn tag() -> Path {
    let top = h(1.0);
    let foot = below_top(6.0);
    Path::polygon(vec![
        (E::N(0.0), top.clone()),
        (f(mm(20.0)), top),
        (f(mm(20.0)), f(format!("Height-{}", mm(3.0)))),
        (f(mm(17.0)), foot.clone()),
        (E::N(0.0), foot),
    ])
    .open()
}

/// A stick figure in the box `(x0, y0)` to `(x1, y1)` as shares: a round head, a body, arms across and two legs.
fn stick(pen: &mut Pen, x0: f64, y0: f64, x1: f64, y1: f64) {
    let (cx, wide, tall) = ((x0 + x1) / 2.0, x1 - x0, y1 - y0);
    let at = |fx: f64, fy: f64| (w(x0 + fx * wide), h(y0 + fy * tall));
    let head_r = 0.12;
    pen.path(Path::ellipse((w(cx), h(y0 + (1.0 - head_r) * tall)), w(head_r * wide * 1.2), h(head_r * tall)).open());
    let (nx, ny) = at(0.5, 1.0 - 2.0 * head_r);
    let (hx, hy) = at(0.5, 0.4);
    pen.path(Path::from(nx, ny).line(hx.clone(), hy.clone()).open());
    let (ax0, ay) = at(0.0, 0.62);
    let (ax1, _) = at(1.0, 0.62);
    pen.path(level(ax0, ax1, ay));
    let (lx0, ly) = at(0.1, 0.0);
    let (lx1, _) = at(0.9, 0.0);
    pen.path(Path::from(lx0, ly.clone()).line(hx.clone(), hy.clone()).line(lx1, ly).open());
}

/// Draws the figure of the two-dimensional master of `look` into the pen.
fn draw_figure(look: &Look, pen: &mut Pen) {
    match fig_of(look.id) {
        Fig::Parts => {}
        Fig::Rect => pen.path(rect()),
        Fig::Rounded => pen.path(rounded("Rounding")),
        Fig::Ellipse => pen.path(Path::full_ellipse()),
        Fig::Disc => {
            pen.path(Path::full_ellipse());
            pen.set("FillForegnd", Cell::with_formula("RGB(0,0,0)", None));
        }
        Fig::Bullseye => {
            pen.path(Path::full_ellipse().open());
            pen.path(ellipse(0.2).unlined());
            pen.set("FillForegnd", Cell::with_formula("RGB(0,0,0)", None));
        }
        Fig::Diamond => pen.path(diamond(0.0)),
        Fig::FilledDiamond => {
            pen.path(diamond(0.0).unlined());
            pen.set("FillForegnd", Cell::with_formula("RGB(0,0,0)", None));
        }
        Fig::Bar => {
            pen.path(rect());
            pen.set("FillForegnd", Cell::with_formula("RGB(0,0,0)", None));
        }
        Fig::Note => {
            let fold = mm(3.0);
            pen.path(Path::polygon(vec![
                (E::N(0.0), E::N(0.0)),
                (w(1.0), E::N(0.0)),
                (w(1.0), f(format!("Height-{fold}"))),
                (f(format!("Width-{fold}")), h(1.0)),
                (E::N(0.0), h(1.0)),
            ]));
            pen.path(
                Path::from(f(format!("Width-{fold}")), h(1.0))
                    .line(f(format!("Width-{fold}")), f(format!("Height-{fold}")))
                    .line(w(1.0), f(format!("Height-{fold}")))
                    .open(),
            );
        }
        Fig::Package => {
            let tab = below_top(4.0);
            pen.path(Path::polygon(vec![(E::N(0.0), E::N(0.0)), (w(1.0), E::N(0.0)), (w(1.0), tab.clone()), (E::N(0.0), tab.clone())]));
            pen.path(Path::polygon(vec![(E::N(0.0), tab.clone()), (w(0.4), tab), (w(0.4), h(1.0)), (E::N(0.0), h(1.0))]));
        }
        Fig::Text => pen.path(rect().open().unlined()),
        Fig::Level => pen.path(level(E::N(0.0), w(1.0), h(0.5))),
        Fig::Upright => pen.path(Path::from(w(0.5), E::N(0.0)).line(w(0.5), h(1.0)).open()),
        Fig::Header(band) => {
            pen.path(rect());
            pen.path(level(E::N(0.0), w(1.0), below_top(band)));
        }
        Fig::LeftStrip(band) => {
            pen.path(rect());
            pen.path(Path::from(f(mm(band)), E::N(0.0)).line(f(mm(band)), h(1.0)).open());
        }
        Fig::Tagged => {
            pen.path(rect().open());
            pen.path(tag());
        }
        Fig::Operand => {
            pen.path(rect().open().unlined());
            pen.path(level(E::N(0.0), w(1.0), h(1.0)));
        }
        Fig::Lifeline { actor } => {
            pen.path(rect().open().unlined());
            if actor {
                stick(pen, 0.3, 0.05, 0.7, 0.95);
            } else {
                pen.path(rect());
            }
            // The stem hangs below the head: 3.646 in on the master's paper.
            pen.path(Path::from(w(0.5), E::N(0.0)).line(w(0.5), f(format!("-{}", mm(3.646 * 25.4)))).open());
        }
        Fig::Stick => {
            pen.path(rect().open().unlined());
            stick(pen, 0.1, 0.0, 0.9, 1.0);
        }
        Fig::Component => {
            pen.path(rect());
            let (x0, x1) = (f(format!("Width-{}", mm(9.0))), f(format!("Width-{}", mm(2.0))));
            let (y0, y1) = (below_top(9.0), below_top(2.0));
            pen.path(Path::polygon(vec![(x0.clone(), y0.clone()), (x1.clone(), y0.clone()), (x1, y1.clone()), (x0.clone(), y1)]).open());
            for (lo, hi) in [(3.0, 4.5), (6.0, 7.5)] {
                let (tx0, tx1) = (f(format!("Width-{}", mm(10.5))), f(format!("Width-{}", mm(7.5))));
                pen.path(Path::polygon(vec![(tx0.clone(), below_top(hi)), (tx1.clone(), below_top(hi)), (tx1, below_top(lo)), (tx0, below_top(lo))]));
            }
        }
        Fig::Artifact => {
            pen.path(rect());
            let (x0, x1, fold) = (f(format!("Width-{}", mm(8.0))), f(format!("Width-{}", mm(2.0))), f(format!("Width-{}", mm(4.0))));
            pen.path(
                Path::from(x0.clone(), below_top(10.0))
                    .line(x1.clone(), below_top(10.0))
                    .line(x1.clone(), below_top(4.0))
                    .line(fold.clone(), below_top(2.0))
                    .line(x0.clone(), below_top(2.0))
                    .line(x0, below_top(10.0))
                    .open(),
            );
            pen.path(Path::from(fold.clone(), below_top(2.0)).line(fold, below_top(4.0)).line(x1, below_top(4.0)).open());
        }
        Fig::Node => {
            let depth = mm(3.175);
            let front_top = f(format!("Height-{depth}"));
            let front_right = f(format!("Width-{depth}"));
            pen.path(Path::polygon(vec![
                (E::N(0.0), E::N(0.0)),
                (front_right.clone(), E::N(0.0)),
                (front_right.clone(), front_top.clone()),
                (E::N(0.0), front_top.clone()),
            ]));
            pen.path(Path::polygon(vec![
                (E::N(0.0), front_top.clone()),
                (f(depth.clone()), h(1.0)),
                (w(1.0), h(1.0)),
                (front_right.clone(), front_top.clone()),
            ]));
            pen.path(Path::polygon(vec![(front_right.clone(), E::N(0.0)), (w(1.0), f(depth)), (w(1.0), h(1.0)), (front_right, front_top)]));
        }
        Fig::Interface { ball } => {
            pen.path(rect().open().unlined());
            let foot = mm(2.0);
            pen.path(Path::polygon(vec![
                (f(format!("Width*0.5-{foot}/2")), E::N(0.0)),
                (f(format!("Width*0.5+{foot}/2")), E::N(0.0)),
                (f(format!("Width*0.5+{foot}/2")), f(foot.clone())),
                (f(format!("Width*0.5-{foot}/2")), f(foot.clone())),
            ]));
            let head = f("Height-Width");
            pen.path(Path::from(w(0.5), f(foot)).line(w(0.5), head).open());
            if ball {
                pen.path(Path::ellipse((w(0.5), f("Height-Width*0.5")), w(0.5), w(0.5)).open());
            } else {
                pen.path(Path::from(E::N(0.0), h(1.0)).arc((w(1.0), h(1.0)), (w(0.5), f("Height-Width*0.5")), E::N(1.0)).open());
            }
        }
        Fig::ChenEntity => {
            pen.path(rect());
            pen.path(
                Path::polygon(vec![
                    (f(mm(1.5)), f(mm(1.5))),
                    (f(format!("Width-{}", mm(1.5))), f(mm(1.5))),
                    (f(format!("Width-{}", mm(1.5))), below_top(1.5)),
                    (f(mm(1.5)), below_top(1.5)),
                ])
                .open()
                .hidden_when("NOT(User.Weak)"),
            );
            pen.path(diamond(0.0).open().hidden_when("NOT(User.Composite)"));
        }
        Fig::ChenAttribute => {
            pen.path(Path::full_ellipse());
            pen.path(ellipse(0.08).open().hidden_when("NOT(User.Multivalue)"));
            pen.set("LinePattern", Cell::with_formula("IF(User.Derived,10,1)", None));
        }
        Fig::ChenRelationship => {
            pen.path(diamond(0.0));
            pen.path(diamond(0.12).open().hidden_when("NOT(User.Identifying)"));
        }
        Fig::DoubleEllipse => {
            pen.path(Path::full_ellipse());
            pen.path(ellipse(0.08).open());
        }
        Fig::Category => {
            pen.path(rect().open().unlined());
            pen.path(Path::ellipse((w(0.5), h(0.6)), w(0.2), h(0.4)));
            pen.path(level(w(0.2), w(0.8), h(0.1)));
            pen.path(level(w(0.2), w(0.8), E::N(0.0)));
        }
        Fig::TwoLines => {
            pen.path(rect().open().unlined());
            pen.path(level(E::N(0.0), w(1.0), E::N(0.0)));
            pen.path(level(E::N(0.0), w(1.0), h(1.0)));
        }
        Fig::OpenBox => pen.path(Path::from(w(1.0), h(1.0)).line(E::N(0.0), h(1.0)).line(E::N(0.0), E::N(0.0)).line(w(1.0), E::N(0.0)).open()),
        Fig::CircleBar => {
            pen.path(Path::full_ellipse());
            pen.path(level(w(0.25), w(0.75), h(0.5)));
        }
        Fig::Capped => {
            pen.path(ellipse(0.05));
            pen.path(level(w(0.35), w(0.65), h(1.0)));
        }
        Fig::Divided(at) => {
            pen.path(rect());
            pen.path(level(E::N(0.0), w(1.0), h(at)));
        }
        Fig::State(band) => {
            // A state never draws a corner tighter than 3 mm.
            pen.path(rounded(&format!("MAX(Rounding,{})", mm(3.0))));
            pen.path(level(E::N(0.0), w(1.0), below_top(band)));
        }
    }
}

/// Draws the figure of a one-dimensional master that is not routed, in its own frame (x along it, y across it, the frame's height its thickness).
fn draw_line_figure(look: &Look, pen: &mut Pen) {
    match look.id {
        // A bar along the line, as thick as the frame.
        "uml-sequence.activation" => pen.path(rect()),
        // DiaCraft's loop: out across the line to the frame's far side, along it and back (M19).
        "uml-sequence.self-message" => {
            pen.path(Path::from(E::N(0.0), E::N(0.0)).line(E::N(0.0), h(1.0)).line(w(1.0), h(1.0)).line(w(1.0), E::N(0.0)).open())
        }
        _ => {}
    }
}

/// The cell of a `User` row's value as the spec writes it.
fn user_cell(value: &str) -> Cell {
    let text = value.trim();
    let number = |t: &str| t.parse::<f64>().ok().filter(|n| n.is_finite());
    if let Some(n) = number(text) {
        return Cell::constant(Value::from_text(&number_text(n)));
    }
    // A length on the master's paper follows the page's drop scale.
    if let Some(n) = text.strip_suffix(" mm").and_then(number) {
        return if n == 0.0 { Cell::constant(Value::from_text("0")).with_unit("MM") } else { Cell::with_formula(&mm(n), None).with_unit("MM") };
    }
    if let Some(n) = text.strip_suffix(" in").and_then(number) {
        return if n == 0.0 {
            Cell::constant(Value::from_text("0")).with_unit("IN")
        } else {
            Cell::with_formula(&mm(n * 25.4), None).with_unit("IN")
        };
    }
    if let Some(n) = text.strip_suffix(" deg").and_then(number) {
        return Cell::constant(Value::from_text(&number_text(n.to_radians()))).with_unit("DEG");
    }
    match text {
        "TRUE" => return Cell::constant(Value::from_text("1")).with_unit("BOOL"),
        "FALSE" => return Cell::constant(Value::from_text("0")).with_unit("BOOL"),
        _ => {}
    }
    if text.starts_with("RGB(") && text.ends_with(')') {
        return Cell::with_formula(&text.replace(' ', ""), None);
    }
    Cell::constant(Value::from_text(value)).with_unit("STR")
}

/// Writes a cell of the master's shape: the names are the family's own, so the model refuses none.
fn put(shape: &mut Shape, addr: &CellAddr, cell: Cell) {
    let written = Arc::make_mut(&mut shape.sheet).set_cell(addr, cell);
    debug_assert!(written.is_ok(), "{written:?}");
}

/// The text block as shares of the box (M6).
fn text_block(shape: &mut Shape, (px, py, bw, bh): (f64, f64, f64, f64)) {
    for (name, formula) in [
        ("TxtPinX", format!("Width*{}", number_text(px))),
        ("TxtPinY", format!("Height*{}", number_text(py))),
        ("TxtWidth", format!("Width*{}", number_text(bw))),
        ("TxtHeight", format!("Height*{}", number_text(bh))),
        ("TxtLocPinX", "TxtWidth*0.5".to_owned()),
        ("TxtLocPinY", "TxtHeight*0.5".to_owned()),
    ] {
        put(shape, &CellAddr::direct(name), Cell::with_formula(&formula, None).with_unit("IN"));
    }
}

/// The family's finisher: draws the master and writes what the specs record that the dress does not.
pub(super) fn finish(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    let Some((facts, look)) = of(spec.id) else { return };
    let mut pen = Pen::new(facts);
    let one_d = facts.one_d();
    if one_d {
        draw_line_figure(look, &mut pen);
    } else {
        draw_figure(look, &mut pen);
    }
    // A routed connector keeps the route the connector tool draws: no geometry of the figure's own.
    let routed = matches!(spec.outline, Outline::Connector(_));
    if routed {
        pen.paths.clear();
    }
    // The connector tool's own path of a routed master stays: the figure replaces every other section.
    let route: Vec<Arc<diacraft_doc::Section>> =
        if routed { shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry").cloned().collect() } else { Vec::new() };
    figure::apply(pen, shape);
    // A rounded figure's corners are its `Rounding` cell: the look's rounding, a fixed length on the master's paper. The dress writes no rounding here.
    if look.rounding_in > 0.0 && matches!(fig_of(look.id), Fig::Rounded | Fig::State(_)) {
        put(shape, &CellAddr::direct("Rounding"), Cell::with_formula(&mm(look.rounding_in * 25.4), None).with_unit("IN"));
    }
    if !route.is_empty() {
        let sheet = Arc::make_mut(&mut shape.sheet);
        for section in route {
            sheet.push_section(section);
        }
    }
    if one_d && !routed {
        figure::frame(facts, units, shape);
    }
    for (name, value) in facts.user {
        put(shape, &CellAddr::in_row("User", None, RowKey::name(name), "Value"), user_cell(value));
    }
    for item in look.menu {
        let row = |cell: &str| CellAddr::in_row("Actions", None, RowKey::name(item.row), cell);
        if item.flyout {
            put(shape, &row("FlyoutChild"), Cell::constant(Value::from_text("1")).with_unit("BOOL"));
        }
        if item.group {
            put(shape, &row("BeginGroup"), Cell::constant(Value::from_text("1")).with_unit("BOOL"));
        }
        if let Some(formula) = item.tick {
            put(shape, &row("Checked"), Cell::with_formula(formula, None).with_unit("BOOL"));
        }
    }
    // A primary key attribute's name is underlined while its cell holds: bit 4 of the first character row's style.
    if !one_d && fig_of(look.id) == Fig::ChenAttribute {
        put(shape, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Style"), Cell::with_formula("IF(User.PrimaryKey,4,0)", None));
    }
    if let Some(block) = look.block.filter(|_| !one_d) {
        text_block(shape, block);
    }
    // The classifiers' header formulas and parts, and the Member's height: last, over the cells above.
    crate::stencil::uml_class::finish(spec.id, shape);
    if look.glue_type != 0 && !routed {
        put(shape, &CellAddr::direct("GlueType"), Cell::constant(Value::from_text(&look.glue_type.to_string())));
    }
    if look.structure == Structure::Line && look.line_pt > 0.0 && routed {
        put(shape, &CellAddr::direct("LineWeight"), Cell::constant(Value::from_text(&number_text(look.line_pt / 72.0))).with_unit("PT"));
    }
    if one_d {
        // A one-dimensional shape DiaCraft makes has no fill: a hollow line end stays see-through.
        put(shape, &CellAddr::direct("FillPattern"), Cell::constant(Value::from_text("0")));
    }
    // A routed connector's master spans the vector its spec records, which a drop gives the instance (`draw::shapes::master_span`).
    if let (true, Some((dx, dy))) = (routed, facts.vector_mm) {
        for (name, value) in [("BeginX", 0.0), ("BeginY", 0.0), ("EndX", dx / 25.4), ("EndY", dy / 25.4)] {
            put(shape, &CellAddr::direct(name), crate::stencil::meta::exact_length(value));
        }
    }
}
