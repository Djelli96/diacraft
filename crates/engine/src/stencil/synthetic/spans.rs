//! **Test-only one-dimensional fixtures**: a line whose end is left of its begin, and a figure with a thickness whose frame is the connector's own, which no shipped master
//! is yet. Compiled only with the `test-support` feature, as all of [`super`] is.

use std::cell::Cell as Held;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, RowKey, Shape, Value};

use super::{Installed, hold};
use crate::stencil::catalogue::Catalogue;
use crate::stencil::dress::More;
use crate::stencil::family::{FAMILIES, Family};
use crate::stencil::meta::Units;
use crate::stencil::{ConnectorLook, LineEnd, MasterSpec, Outline, StencilSpec, number_text, pt, shipped_stencils, tree};

/// A line 26 mm long whose end is left of its begin.
pub const LEFT: &str = "spans.left";
/// A figure 1 inch long and 10 mm thick, whose frame the connector path makes.
pub const THICK: &str = "spans.thick";
/// A routed link with a connection point 5 mm from its begin and one a quarter of its width along.
pub const ROUTED: &str = "spans.routed";

const SERIES: u16 = 901;
const LEFT_INCHES: f64 = 26.0 / 25.4;
const THICK_INCHES: f64 = 10.0 / 25.4;

const fn line(at: u16, id: &'static str, name: &'static str, width: f64, height: f64) -> MasterSpec {
    MasterSpec {
        identity: (SERIES, at),
        more: &More::NONE,
        id,
        name,
        width,
        height,
        outline: Outline::Fixed1D { look: ConnectorLook::plain(LineEnd::None, LineEnd::None), paths: &[] },
        points: &[],
    }
}

static MASTERS: [MasterSpec; 3] = [
    line(1, LEFT, "Leftward Line", LEFT_INCHES, 0.0),
    line(2, THICK, "Thick Line", 1.0, THICK_INCHES),
    MasterSpec {
        identity: (SERIES, 3),
        more: &More::NONE,
        id: ROUTED,
        name: "Routed Link With a Point",
        width: 1.0,
        height: 0.0,
        outline: Outline::Connector(ConnectorLook::plain(LineEnd::None, LineEnd::None)),
        points: &[pt(0.2, 0.0, 0.0, -1.0), pt(0.25, 0.0, 0.0, -1.0)],
    },
];
const POINT_INCHES: f64 = 5.0 / 25.4;

static STENCILS: [StencilSpec; 1] = [StencilSpec::closed("span-fixtures", "Span Test Shapes", &tree::GENERAL, &MASTERS)];

/// The ends of the master and, for the thick one, its height, which follows the drop scale.
fn finish(spec: &MasterSpec, _: Units, shape: &mut Shape) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    let end = if spec.id == LEFT { -LEFT_INCHES } else { spec.width };
    for (name, value) in [("BeginX", 0.0), ("BeginY", 0.0), ("EndX", end), ("EndY", 0.0)] {
        let written = sheet.set_cell(&CellAddr::direct(name), Cell::constant(Value::from_text(&number_text(value))).with_unit("IN"));
        debug_assert!(written.is_ok(), "{written:?}");
    }
    if spec.id == ROUTED {
        let place = format!("{}*IF(DropOnPageScale>0,DropOnPageScale,1)", number_text(POINT_INCHES));
        let written = sheet.set_cell(&CellAddr::in_row("Connection", None, RowKey::Ix(0), "X"), Cell::with_formula(&place, None).with_unit("IN"));
        debug_assert!(written.is_ok(), "{written:?}");
        let share = sheet.set_cell(&CellAddr::in_row("Connection", None, RowKey::Ix(1), "X"), Cell::with_formula("Width*0.25", None).with_unit("IN"));
        debug_assert!(share.is_ok(), "{share:?}");
    }
    if spec.id == THICK {
        let height = format!("{}*IF(DropOnPageScale>0,DropOnPageScale,1)", number_text(THICK_INCHES));
        let written = sheet.set_cell(&CellAddr::direct("Height"), Cell::with_formula(&height, None).with_unit("IN"));
        debug_assert!(written.is_ok(), "{written:?}");
    }
}

static FAMILY: Family = Family { stencils: &STENCILS, finish: Some(finish), ..Family::EMPTY };

fn build() -> &'static Catalogue {
    let mut all: Vec<StencilSpec> = shipped_stencils().to_vec();
    all.extend_from_slice(&STENCILS);
    let mut families: Vec<&'static Family> = FAMILIES.to_vec();
    families.push(&FAMILY);
    Box::leak(Box::new(Catalogue::with_families(Box::leak(all.into_boxed_slice()), Box::leak(families.into_boxed_slice()))))
}

/// For as long as it lives, the engine of the calling thread also reads the span fixtures.
#[must_use]
pub fn install() -> Installed {
    thread_local! {
        static BUILT: Held<Option<&'static Catalogue>> = const { Held::new(None) };
    }
    hold(&BUILT, build)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use serde_json::{Value, json};

    use super::*;
    use crate::Session;

    fn run(s: &mut Session, command: &str, params: Value) -> Value {
        s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
    }

    /// A metric page, at `drawing` millimetres to a paper millimetre.
    fn page(drawing: f64) -> (Session, u32) {
        let mut s = Session::new();
        run(&mut s, "file.new", json!({}));
        let page = s.document().unwrap().pages.iter().next().unwrap().id;
        run(&mut s, "page.scale", json!({"page": page, "paper": 1, "paper_unit": "mm", "drawing": drawing, "drawing_unit": "mm"}));
        (s, page)
    }

    /// A cell of the shape in millimetres.
    fn mm(s: &mut Session, page: u32, id: u64, cell: &str) -> f64 {
        let answer = run(s, "sheet.cell", json!({"id": id, "page": page, "cell": cell}));
        let value = answer["value"].as_f64().unwrap();
        match answer["unit"].as_str() {
            Some("MM") => value,
            _ => value * 25.4,
        }
    }

    /// A one-dimensional master drops along its own span, centred on the drop: leftward, slanted, routed or not, and upright.
    #[test]
    fn a_line_drops_along_its_masters_span_centred_on_the_drop() {
        let _fixture = install();
        for (master, (across, up)) in [
            (LEFT, (-26.0, 0.0)),
            ("connectors.dynamic-connector", (30.0, -30.0)),
            ("connectors.line-curve-connector", (-20.0, -20.0)),
            ("graph-math.multi-line", (26.0, 26.0)),
            ("blocks-perspective.1d-up-down-arrow", (0.0, 40.0)),
        ] {
            let (mut s, p) = page(1.0);
            let id = run(&mut s, "shape.drop", json!({"master": master, "page": p, "x": 4, "y": 4}))["id"].as_u64().unwrap();
            let [bx, by, ex, ey] = ["BeginX", "BeginY", "EndX", "EndY"].map(|c| mm(&mut s, p, id, c));
            assert!((ex - bx - across).abs() < 1e-4 && (ey - by - up).abs() < 1e-4, "{master}: ({bx}, {by}) to ({ex}, {ey})");
            assert!(((bx + ex) / 2.0 - 101.6).abs() < 1e-4 && ((by + ey) / 2.0 - 101.6).abs() < 1e-4, "{master}: about the drop");
        }
    }

    /// A routed master's own connection points take the drop scale once beyond the range of eight and none within it: a fixed distance from its begin, and a share of the width, which
    /// follows the width the drop gave.
    #[test]
    fn a_routed_masters_points_take_the_drop_scale_once() {
        let _fixture = install();
        for (k, factor) in [(1.0, 1.0), (4.0, 1.0), (20.0, 20.0)] {
            let (mut s, p) = page(k);
            let id = run(&mut s, "shape.drop", json!({"master": ROUTED, "page": p, "x": 4, "y": 4}))["id"].as_u64().unwrap();
            let x = mm(&mut s, p, id, "Connections.X1");
            assert!((x - 5.0 * factor).abs() < 1e-3, "1:{k}: the point {x} mm from the begin");
            let (share, width) = (mm(&mut s, p, id, "Connections.X2"), mm(&mut s, p, id, "Width"));
            assert!((share - width * 0.25).abs() < 1e-3, "1:{k}: the point {share} mm along a width of {width} mm");
        }
    }

    /// A figure with a thickness and the connector's frame keeps its height, inherited at 1:1, and on a page at 1:20 both its length and its height keep their paper size.
    #[test]
    fn a_thick_figure_keeps_its_height_and_its_paper_size_beyond_the_range() {
        let _fixture = install();
        for k in [1.0, 20.0] {
            let (mut s, p) = page(k);
            let answer = run(&mut s, "shape.drop", json!({"master": THICK, "page": p, "x": 4.0 * k, "y": 4.0 * k}));
            let id = answer["id"].as_u64().unwrap();
            let (width, height) = (mm(&mut s, p, id, "Width"), mm(&mut s, p, id, "Height"));
            assert!((width - 25.4 * k).abs() < 1e-3 && (height - 10.0 * k).abs() < 1e-3, "1:{k}: {width} by {height}");
        }
    }
}
