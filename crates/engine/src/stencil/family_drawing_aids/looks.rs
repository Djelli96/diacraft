//! Pieces of drawing the stencils share: a box, a line along a one-dimensional master, a dimension's lines and an arrowhead. Every place is a share of the box or a formula, so that a
//! resize reshapes the figure (for the fixed lengths, which follow the drop factor).

use super::build::Figure;
use crate::stencil::family_general::figure::{Facts, Path, f, h, mm, w};

/// The whole box, outlined only.
pub(super) fn outline(fig: &mut Figure) {
    fig.pen.path(Path::shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]).open());
}

/// The line of a one-dimensional master, from its begin to its end through the middle of its height.
pub(super) fn line(fig: &mut Figure) {
    fig.pen.path(Path::from(w(0.0), h(0.5)).line(w(1.0), h(0.5)).open());
}

/// An open arrowhead `long` millimetres long at the place (`x`, `y`) pointing along `dx` (1 to the right, -1 to the left) on a level line: two strokes.
pub(super) fn arrowhead(fig: &mut Figure, x: &str, y: &str, dx: f64) {
    let back = format!("{x}{}{}", if dx > 0.0 { "-" } else { "+" }, mm(2.0));
    let up = format!("{y}+{}", mm(0.6));
    let down = format!("{y}-{}", mm(0.6));
    fig.pen.path(Path::from(f(back.clone()), f(up)).line(f(x), f(y)).line(f(back), f(down)).open());
}

/// A dimension's lines on a one-dimensional master (M18): two extension lines at its ends, from its line to its height, and the dimension line between them at the place of its first
/// handle, with an arrowhead at each end.
pub(super) fn dimension_line(fig: &mut Figure) {
    let at = if fig.pen.facts.handles.is_empty() { "Height".to_owned() } else { "Controls.Row_1.Y".to_owned() };
    fig.pen.path(Path::from(w(0.0), h(0.0)).line(w(0.0), f(at.clone())).open());
    fig.pen.path(Path::from(w(1.0), h(0.0)).line(w(1.0), f(at.clone())).open());
    fig.pen.path(Path::from(w(0.0), f(at.clone())).line(w(1.0), f(at.clone())).open());
    arrowhead(fig, "0", &at, -1.0);
    arrowhead(fig, "Width", &at, 1.0);
}

/// What a master draws where its stencil's drawing gives it nothing of its own: its line, or its box.
pub(super) fn plain(facts: &Facts, fig: &mut Figure) {
    if facts.one_d() { line(fig) } else { outline(fig) }
}

/// The paths of the drawing words `text` (shares of the box, `~` stroked only, `{formula}` hidden while true) on the master's box.
pub(super) fn words(fig: &mut Figure, text: &str) {
    let (width, height) = fig.pen.facts.metric_mm;
    let aspect = if height > 0.0 { width / height } else { 1.0 };
    // A box that draws nothing (`^`) is read apart: the reader joins the stroked paths of one condition into one section, and a stroke joined to that box would draw nothing.
    let (boxes, rest): (Vec<&str>, Vec<&str>) = text.split(';').map(str::trim).filter(|p| !p.is_empty()).partition(|p| p.starts_with('^'));
    for part in [boxes.join("; "), rest.join("; ")] {
        for path in crate::stencil::family_engineering_process::kit::paths(&part, aspect) {
            fig.pen.path(path);
        }
    }
}

/// The words of a master from a stencil's table, by id; `None` where the table has none.
pub(super) fn find(table: &'static [(&'static str, &'static str)], id: &str) -> Option<&'static str> {
    table.iter().find(|(known, _)| *known == id).map(|(_, text)| *text)
}

/// A one-dimensional leader from its begin to its end, which bends through its first handle (`bend`), curves through it (`curve`) or runs straight, with the line's own end mark at its
/// end (the point it describes).
pub(super) fn leader(fig: &mut Figure, shape: Leader) {
    let path = Path::from(w(0.0), h(0.0));
    let path = match shape {
        Leader::Straight => path.line(w(1.0), h(0.0)),
        Leader::Bent => path.line(f("Controls.Row_1"), f("Controls.Row_1.Y")).line(w(1.0), h(0.0)),
        Leader::Curved => path.arc((w(1.0), h(0.0)), (f("Controls.Row_1"), f("Controls.Row_1.Y")), crate::stencil::family_general::figure::E::N(1.0)),
    };
    fig.pen.path(path.open());
    // The arrowhead at the end the leader points to, drawn in the figure.
    arrowhead(fig, "Width", "0", 1.0);
    // The text block stands at the begin end (M6: 25 by 18.6 mm), and Show Box frames it while the menu's cell is on.
    for (cell, text) in [
        ("TxtWidth", mm(25.0)),
        ("TxtHeight", mm(18.63)),
        ("TxtPinX", "0".to_owned()),
        ("TxtPinY", "0".to_owned()),
        ("TxtLocPinX", "TxtWidth".to_owned()),
        ("TxtLocPinY", "TxtHeight*0.5".to_owned()),
    ] {
        fig.pen.length(cell, text);
    }
    let (x0, x1) = ("TxtPinX-TxtLocPinX", "TxtPinX-TxtLocPinX+TxtWidth");
    let (y0, y1) = ("TxtPinY-TxtLocPinY", "TxtPinY-TxtLocPinY+TxtHeight");
    let frame = Path::polygon(vec![(f(x0), f(y0)), (f(x1), f(y0)), (f(x1), f(y1)), (f(x0), f(y1))]).open();
    let spec_has_box = fig.pen.facts.id.starts_with("annotations.callout-");
    if spec_has_box {
        fig.pen.path(frame.hidden_when("User.ShowBox=0"));
    }
}

/// How a leader runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Leader {
    Straight,
    Bent,
    Curved,
}

/// `path`, hidden while `formula` is true where the master holds the `User` row `cell` its menu writes, and always shown where it holds none.
pub(super) fn hide_if(path: Path, spec: &crate::stencil::MasterSpec, cell: &str, formula: &str) -> Path {
    let held = spec.catalog().is_some_and(|c| c.user.iter().any(|row| row.name == cell));
    if held { path.hidden_when(formula) } else { path }
}
