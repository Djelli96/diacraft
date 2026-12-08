//! The Blocks listing: its own masters, then the thirteen connectors and lines it shares with Connectors (positions 29 to 41).
//!
//! * Our rule: a shared connector is one master with one identity, Connectors'. What Blocks' own measurements say differently is written on the instance a drop from Blocks
//!   makes and never on the master: the 0.75 pt line, no layer, the US length of the Double tree square, the handle, point, text and menu places of the connectors that have them,
//!   and the fill. The six closed-body figures (Dotted line, Mid-arrow, Mid-arrow dotted, Arced arrow, Dot & arrow, Double arrowhead) drop filled white; the other seven drop with No Fill.

use diacraft_doc::{Cell, CellAddr, RowKey, Shape, Sheet, Value};

use super::super::figure::mm;
use crate::stencil::family_extras::connectors::SHARED_WITH_BLOCKS;
use crate::stencil::meta::{Size, Sizes, Units, exact_length};
use crate::stencil::{Context, MasterSpec, Member, number_text};

/// The six shared connectors whose closed body Blocks' own drop fills white (the owner's exception, per master).
pub(in crate::stencil) const FILLED: [&str; 6] = [
    "connectors.dotted-line",
    "connectors.mid-arrow",
    "connectors.mid-arrow-dotted",
    "connectors.arced-arrow",
    "connectors.dot-and-arrow",
    "connectors.double-arrowhead",
];

/// The US length Blocks records for the Double tree square, in inches, and its metric one in millimetres.
const TREE_US_IN: f64 = 0.75;
const TREE_METRIC_MM: f64 = 20.0;

/// Writes a cell of a shape being given Blocks' cells. The names are the builder's own, so the model refuses none; a write it does refuse (a
/// row a drawing deleted) is reported and leaves the sheet as it was, never taking the drop down.
fn put(sheet: &mut Sheet, addr: &CellAddr, cell: Cell) {
    if let Err(why) = sheet.set_cell(addr, cell) {
        log::warn!("a Blocks cell at {addr:?} was refused: {why}");
    }
}

fn constant(value: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(value)))
}

fn formula(text: &str) -> Cell {
    Cell::with_formula(text, None).with_unit("IN")
}

fn in_row(section: &str, row: RowKey, cell: &str) -> CellAddr {
    CellAddr::in_row(section, None, row, cell)
}

/// The way a connector leaves a point, where Blocks records the way it arrives and Connectors records none.
fn leaving(sheet: &mut Sheet, point: u32, (x, y): (f64, f64)) {
    put(sheet, &in_row("Connection", RowKey::Ix(point), "DirX"), constant(x));
    put(sheet, &in_row("Connection", RowKey::Ix(point), "DirY"), constant(y));
}

/// The size handle Blocks places 1.5 mm from the left end, keeping that distance: the size it sets is its distance from that end, held to the least of the master (`least`, mm).
fn handle_from_the_left(sheet: &mut Sheet, least: f64) {
    put(sheet, &in_row("Control", RowKey::name("Size"), "X"), formula(&mm(1.5)));
    put(sheet, &in_row("Control", RowKey::name("Size"), "XCon"), constant(2.0));
    put(sheet, &in_row("User", RowKey::name("Size"), "Value"), formula(&format!("MAX({},ABS(Controls.Size))", mm(least))));
}

/// The ends of a Double tree square dropped on a US page, 0.75 in apart about the middle the drop gave them.
fn tree_length(shape: &mut Shape) {
    let held = |name: &str| shape.sheet.cell(name).and_then(|c| c.value.as_ref()).and_then(Value::number);
    let (Some(bx), Some(by), Some(ex), Some(ey)) = (held("BeginX"), held("BeginY"), held("EndX"), held("EndY")) else { return };
    let ratio = TREE_US_IN * 25.4 / TREE_METRIC_MM;
    let (mx, my) = ((bx + ex) / 2.0, (by + ey) / 2.0);
    let sheet = std::sync::Arc::make_mut(&mut shape.sheet);
    for (name, at, middle) in [("BeginX", bx, mx), ("BeginY", by, my), ("EndX", ex, mx), ("EndY", ey, my)] {
        put(sheet, &CellAddr::direct(name), exact_length(middle + (at - middle) * ratio));
    }
}

/// The cells a drop from Blocks writes on the instance of a shared connector.
fn blocks_copy(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    if spec.id == "connectors.double-tree-square" && units == Units::Us {
        tree_length(shape);
    }
    let sheet = std::sync::Arc::make_mut(&mut shape.sheet);
    put(sheet, &CellAddr::direct("LineWeight"), constant(0.75 / 72.0).with_unit("PT"));
    let filled = FILLED.contains(&spec.id);
    put(sheet, &CellAddr::direct("FillPattern"), constant(f64::from(u8::from(filled))));
    if filled {
        // Index 1 of the drawing's colours: white.
        put(sheet, &CellAddr::direct("FillForegnd"), constant(1.0));
    }
    // Points leave against the way Blocks records a connector arriving: up (0, -1), left (1, 0).
    match spec.id {
        "connectors.mid-arrow" => leaving(sheet, 1, (1.0, 0.0)),
        "connectors.dotted-line" => {
            handle_from_the_left(sheet, 0.5);
            leaving(sheet, 0, (0.0, -1.0));
        }
        "connectors.mid-arrow-dotted" => {
            handle_from_the_left(sheet, 1.2);
            leaving(sheet, 0, (0.0, -1.0));
            // The words keep below the dots as they grow: 4.605 mm under the line at the master's size.
            put(sheet, &CellAddr::direct("TxtPinY"), formula(&format!("-(ABS(Controls.Size)+{})", mm(3.105))));
        }
        "connectors.arced-arrow" => {
            handle_from_the_left(sheet, 0.5);
            leaving(sheet, 0, (0.0, -1.0));
        }
        "connectors.dot-and-arrow" => {
            handle_from_the_left(sheet, 0.8);
            leaving(sheet, 0, (0.0, -1.0));
            let item = |cell: &str| in_row("Actions", RowKey::name("Right"), cell);
            put(sheet, &item("Menu"), Cell::constant(Value::from_text("Points Left")).with_unit("STR"));
            put(sheet, &item("Checked"), Cell::with_formula("NOT(User.Right)", None).with_unit("BOOL"));
        }
        "connectors.single-arrowhead" => {
            handle_from_the_left(sheet, 0.5);
            // The point is the arrowhead's, where the handle stands.
            put(sheet, &in_row("Connection", RowKey::Ix(0), "X"), formula("Controls.Size"));
        }
        "connectors.double-arrowhead" => {
            handle_from_the_left(sheet, 0.5);
            leaving(sheet, 0, (0.0, -1.0));
        }
        _ => {}
    }
}

/// What differs in Blocks for a shared connector: no layer, and the instance's own cells.
const SHARED: Context = Context { layers: Some(&[]), instance: Some(blocks_copy), ..Context::NONE };

static COPY: Context = SHARED;

/// The Double tree square also has a US length of its own.
static TREE_SQUARE: Context = Context {
    sizes: Some(Sizes::Observed {
        us: Some(Size { width: TREE_US_IN, height: 0.0 }),
        metric: Some(Size { width: TREE_METRIC_MM / 25.4, height: 0.0 }),
    }),
    ..SHARED
};

/// A shared connector as Blocks lists it.
const fn shared(at: usize) -> Member {
    Member::with(SHARED_WITH_BLOCKS[at], &COPY)
}

/// Blocks' listing in the order of its spec.
pub(in crate::stencil) static MEMBERS: [Member; 41] = [
    Member::of("blocks.box"),
    Member::of("blocks.circle"),
    Member::of("blocks.diamond"),
    Member::of("blocks.layered-box"),
    Member::of("blocks.3d-box"),
    Member::of("blocks.3d-circle"),
    Member::of("blocks.button"),
    Member::of("blocks.auto-height-box"),
    Member::of("blocks.auto-size-box"),
    Member::of("blocks.arrow-box"),
    Member::of("blocks.double-arrow-box"),
    Member::of("blocks.quad-arrow-box"),
    Member::of("blocks.1d-single"),
    Member::of("blocks.1d-double"),
    Member::of("blocks.1d-single-open"),
    Member::of("blocks.2d-single"),
    Member::of("blocks.2d-double"),
    Member::of("blocks.2d-single-open"),
    Member::of("blocks.curved-arrow"),
    Member::of("blocks.open-closed-bar"),
    Member::of("blocks.concentric-layer-1"),
    Member::of("blocks.concentric-layer-2"),
    Member::of("blocks.concentric-layer-3"),
    Member::of("blocks.concentric-center"),
    Member::of("blocks.partial-layer-1"),
    Member::of("blocks.partial-layer-2"),
    Member::of("blocks.partial-layer-3"),
    Member::of("blocks.partial-layer-4"),
    Member::with(SHARED_WITH_BLOCKS[0], &TREE_SQUARE),
    shared(1),
    shared(2),
    shared(3),
    shared(4),
    shared(5),
    shared(6),
    shared(7),
    shared(8),
    shared(9),
    shared(10),
    shared(11),
    shared(12),
];
