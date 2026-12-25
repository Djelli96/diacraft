//! The sizes the tester measured on a page, by the stencil of the table they hold a scale to: a measured size is the instance's
//! in drawing units, a blank-page size the one the tester read on a metric drawing at 1:1 (the per-stencil specs' M5).
//!
//! Sources, each per-stencil spec's M5 and M20.

use super::super::Extent::{self, Box, Line, Width};
use super::super::StencilScale;
use crate::stencil::meta::Units::{self, Metric as M, Us as U};
use Page::{Blank, Template};

/// A master of Plumbing measured on the blank page and on the metric Plumbing and Piping Plan.
macro_rules! plumbing {
    ($($master:literal: $blank:expr => $plan:expr;)*) => {
        &[$(blank($master, $blank), metric($master, "plumbing_piping_plan", 50.0, $plan),)* us("boiler", "plumbing_piping_plan", 48.0, Box(914.4, 1219.2))]
    };
}

/// A master of Irrigation measured on the blank page and on the metric Site Plan.
macro_rules! irrigation {
    ($($master:literal: $blank:expr => $plan:expr;)*) => {
        &[$(blank($master, $blank), metric($master, "site_plan", 200.0, $plan),)*]
    };
}

/// A symbol of ten millimetres square on the blank page, 500 mm on the metric 1:50 page and `us_mm` on the US 1:48 page of `template`.
macro_rules! symbol_rows {
    ($master:literal, $template:literal, $us_mm:expr) => {
        &[blank($master, Box(10.0, 10.0)), metric($master, $template, 50.0, Box(500.0, 500.0)), us($master, $template, 48.0, Box($us_mm, $us_mm))]
    };
}

/// A line of the pipes stencils: 20 mm on the blank page, 1,000 mm on the metric 1:50 page and 1,219.2 mm on the US 1:48 page.
macro_rules! pipe_rows {
    ($master:literal) => {
        &[
            blank($master, Line(20.0)),
            metric($master, "plumbing_piping_plan", 50.0, Line(1000.0)),
            us($master, "plumbing_piping_plan", 48.0, Line(1219.2)),
        ]
    };
}

/// The In-line valves of a valves stencil: 10 by 5 mm on the blank page, 500 by 250 mm on the metric 1:50 page and 609.6 by 304.8 mm on the US 1:48 page.
macro_rules! valve_rows {
    () => {
        &[
            blank("in_line_valves", Box(10.0, 5.0)),
            metric("in_line_valves", "plumbing_piping_plan", 50.0, Box(500.0, 250.0)),
            us("in_line_valves", "plumbing_piping_plan", 48.0, Box(609.6, 304.8)),
        ]
    };
}

/// A rack master measured on the metric (1:20) and the US (1:12) Rack Diagram: its drawing sizes in millimetres, the US ones from inches.
macro_rules! rack_rows {
    ($($master:literal: $metric:expr, $us:expr;)*) => {
        &[$(metric($master, "rack_diagram", 20.0, $metric), us($master, "rack_diagram", 12.0, $us),)*]
    };
}

/// The measured sizes, by the stencil id of the table's row.
pub(super) static MEASURED: &[(&str, &[Measured])] = &[
    (
        "walls-shell-structure",
        &[
            blank("door", Box(9.0, 1.5)),
            metric("door", "floor_plan", 50.0, Box(900.0, 150.0)),
            us("door", "floor_plan", 48.0, Box(762.0, 152.4)),
            us("door", "crime_scene", 50.0, Box(762.0, 152.4)),
            blank("grid_origin", Box(20.0, 20.0)),
            metric("grid_origin", "floor_plan", 50.0, Box(1000.0, 1000.0)),
            us("grid_origin", "floor_plan", 48.0, Box(1219.2, 1219.2)),
            us("grid_origin", "crime_scene", 50.0, Box(1270.0, 1270.0)),
        ],
    ),
    (
        "building-core",
        &[
            blank("straight_staircase", Box(254.0, 305.0)).noted(Note::LeastSize),
            metric("straight_staircase", "floor_plan", 50.0, Box(2388.0, 914.0)),
            blank("elevator", Box(2709.0, 2489.0)).noted(Note::LeastSize),
            metric("elevator", "floor_plan", 50.0, Box(2709.0, 2489.0)),
        ],
    ),
    (
        "cabinets",
        &[
            blank("l_shaped_countertop", Box(610.0, 610.0)).noted(Note::LeastSize),
            metric("l_shaped_countertop", "home_plan", 50.0, Box(1270.0, 1270.0)),
        ],
    ),
    (
        "cubicles",
        &[
            blank("corner_surface", Box(50.8, 50.8)),
            metric("corner_surface", "office_layout", 25.0, Box(1270.0, 1270.0)),
            metric("corner_surface", "space_plan", 100.0, Box(5080.0, 5080.0)),
            us("corner_surface", "office_layout", 24.0, Box(1219.2, 1219.2)),
            us("corner_surface", "space_plan", 96.0, Box(1219.2, 1219.2)),
        ],
    ),
    (
        "garden-accessories",
        &[
            blank("masonry_fence", Box(24.38, 0.02)).noted(Note::Unexplained),
            metric("masonry_fence", "site_plan", 200.0, Box(2438.4, 190.0)),
            metric("masonry_fence", "home_plan", 50.0, Box(2438.4, 190.0)),
            blank("chain_link_gate", Box(10.01, 9.13)),
            metric("chain_link_gate", "site_plan", 200.0, Box(1100.0, 1003.08)),
            metric("chain_link_gate", "home_plan", 50.0, Box(1100.0, 1003.08)),
            blank("brick_pathway_1", Box(19.02, 9.14)),
            metric("brick_pathway_1", "site_plan", 200.0, Box(951.0, 457.0)),
            metric("brick_pathway_1", "home_plan", 50.0, Box(951.0, 457.0)),
            blank("brick_pathway_2", Box(19.0, 9.14)),
            metric("brick_pathway_2", "site_plan", 200.0, Box(950.0, 457.0)),
            metric("brick_pathway_2", "home_plan", 50.0, Box(950.0, 457.0)),
            blank("brick_pathway_3", Box(19.04, 9.14)),
            metric("brick_pathway_3", "site_plan", 200.0, Box(952.0, 457.0)),
            metric("brick_pathway_3", "home_plan", 50.0, Box(952.0, 457.0)),
            blank("brick_pathway_4", Box(19.04, 9.14)),
            metric("brick_pathway_4", "site_plan", 200.0, Box(952.0, 457.0)),
            metric("brick_pathway_4", "home_plan", 50.0, Box(952.0, 457.0)),
            blank("brick_pathway_5", Box(19.12, 9.14)),
            metric("brick_pathway_5", "site_plan", 200.0, Box(956.0, 457.0)),
            metric("brick_pathway_5", "home_plan", 50.0, Box(956.0, 457.0)),
            blank("brick_pathway_6", Box(19.04, 9.14)),
            metric("brick_pathway_6", "site_plan", 200.0, Box(952.0, 457.0)),
            metric("brick_pathway_6", "home_plan", 50.0, Box(952.0, 457.0)),
            blank("cobblestone_pathway_1", Box(18.28, 9.14)),
            metric("cobblestone_pathway_1", "site_plan", 200.0, Box(914.0, 457.0)),
            metric("cobblestone_pathway_1", "home_plan", 50.0, Box(914.0, 457.0)),
            blank("cobblestone_pathway_2", Box(18.28, 9.14)),
            metric("cobblestone_pathway_2", "site_plan", 200.0, Box(914.0, 457.0)),
            metric("cobblestone_pathway_2", "home_plan", 50.0, Box(914.0, 457.0)),
            blank("cobblestone_pathway_3", Box(18.28, 8.64)),
            metric("cobblestone_pathway_3", "site_plan", 200.0, Box(914.0, 432.0)),
            metric("cobblestone_pathway_3", "home_plan", 50.0, Box(914.0, 432.0)),
            blank("cobblestone_pathway_4", Box(18.28, 9.14)),
            metric("cobblestone_pathway_4", "site_plan", 200.0, Box(914.0, 457.0)),
            metric("cobblestone_pathway_4", "home_plan", 50.0, Box(914.0, 457.0)),
        ],
    ),
    (
        "plumbing",
        plumbing! {
            "boiler": Box(20.0, 30.0) => Box(1000.0, 1500.0);
            "convector": Box(30.0, 2.5) => Box(1500.0, 125.0);
            "heater_cooler": Box(10.0, 10.0) => Box(500.0, 500.0);
            "heating_cooling_coil": Line(5.0) => Line(250.0);
            "pump": Box(10.0, 10.0) => Box(500.0, 500.0);
            "radiant_panel_plan": Box(30.0, 2.5) => Box(1500.0, 125.0);
            "radiant_panel_face": Box(20.0, 10.0) => Box(1000.0, 500.0);
            "radiator": Box(30.0, 2.5) => Box(1500.0, 125.0);
            "pipe_coils": Box(20.0, 10.0) => Box(1000.0, 500.0);
            "tank_open_closed": Box(20.0, 15.0) => Box(1000.0, 750.0);
            "water_surface": Line(19.8) => Line(990.0);
            "basin": Box(10.0, 10.0) => Box(500.0, 500.0);
            "bath": Box(20.0, 10.0) => Box(1000.0, 500.0);
            "shower_head": Box(5.0, 5.0) => Box(250.0, 250.0);
            "sink_unit": Box(20.0, 10.0) => Box(1000.0, 500.0);
            "toilet_1": Box(10.0, 10.0) => Box(500.0, 500.0);
            "toilet_2": Box(10.0, 10.0) => Box(500.0, 500.0);
            "towel_rail": Box(10.0, 0.5) => Box(500.0, 25.0);
            "basin_side": Box(10.0, 5.0) => Box(500.0, 250.0);
            "bath_side": Box(20.0, 5.0) => Box(1000.0, 250.0);
            "end_view": Box(10.0, 5.0) => Box(500.0, 250.0);
            "toilet_side": Box(10.0, 10.0) => Box(500.0, 500.0);
        },
    ),
    (
        "irrigation",
        irrigation! {
            "var_circ_spray_head": Box(90.0, 90.0) => Box(9000.0, 9000.0);
            "var_rect_spray_head": Box(60.0, 25.0) => Box(6000.0, 2500.0);
            "drip_line": Line(30.0) => Line(6000.0);
            "lateral_line": Line(25.0) => Line(5000.0);
            "main_line": Line(25.0) => Line(5000.0);
            "backflow_preventer": Box(13.5, 7.5) => Box(2700.0, 1500.0);
            "controller": Box(7.5, 7.5) => Box(1500.0, 1500.0);
            "hose_bib": Box(11.0, 5.0) => Box(2200.0, 1000.0);
            "valve": Box(7.5, 7.5) => Box(1500.0, 1500.0);
            "valve_key_symbol": Box(7.5, 7.5) => Box(1500.0, 1500.0);
            "water_meter": Box(7.5, 7.5) => Box(1500.0, 1500.0);
        },
    ),
    ("hvac-ductwork", &[blank("straight_duct", Box(15.0, 6.0)), metric("straight_duct", "hvac_plan", 50.0, Box(1500.0, 600.0))]),
    (
        "warehouse-shipping",
        &[blank("container_ramp", Box(7620.0, 19.3)).noted(Note::LeastSize), metric("container_ramp", "plant_layout", 50.0, Box(7620.0, 1930.0))],
    ),
    (
        "parking-roads",
        &[blank("parking_strip_1", Box(18.91, 5553.51)).noted(Note::LeastSize), metric("parking_strip_1", "site_plan", 200.0, Box(9453.0, 5553.51))],
    ),
    (
        "sport-fields-recreation",
        &[
            blank("tennis_court", Box(22.0, 47.6)),
            metric("tennis_court", "site_plan", 200.0, Box(11000.0, 23800.0)),
            us("tennis_court", "site_plan", 120.0, Box(10972.8, 23774.4)),
        ],
    ),
    (
        "crime-scene-indoor",
        &[
            blank("room", Box(63.5, 50.8)),
            metric("room", "crime_scene", 50.0, Box(3048.0, 2438.4)),
            us("room", "crime_scene", 50.0, Box(3048.0, 2438.4)),
            blank("lamp", Box(3.57, 3.57)),
            metric("lamp", "crime_scene", 50.0, Box(457.2, 457.2)),
        ],
    ),
    ("crime-scene-evidence", &[blank("generic_evidence", Box(16.68, 16.68)), metric("generic_evidence", "crime_scene", 50.0, Box(2133.6, 2133.6))]),
    ("crime-scene-outdoor", &[blank("cactus", Box(63.5, 63.5)), metric("cactus", "crime_scene", 50.0, Box(3048.0, 3048.0))]),
    (
        "electrical-telecom",
        &[
            blank("batten_fluores", Box(12.0, 0.5)),
            metric("batten_fluores", "floor_plan", 50.0, Box(1200.0, 50.0)),
            blank("modular_fluores", Box(12.0, 6.0)),
            metric("modular_fluores", "floor_plan", 50.0, Box(1200.0, 600.0)),
            blank("multi_light_bar", Box(12.0, 2.8)),
            metric("multi_light_bar", "floor_plan", 50.0, Box(600.0, 140.0)),
            us("multi_light_bar", "floor_plan", 48.0, Box(609.6, 139.7)),
            us("multi_light_bar", "crime_scene", 50.0, Box(609.6, 139.7)),
            blank("service_panels", Box(1.6, 6.0)),
            metric("service_panels", "floor_plan", 50.0, Box(80.0, 300.0)),
            us("service_panels", "floor_plan", 48.0, Box(76.2, 304.8)),
            us("service_panels", "crime_scene", 50.0, Box(76.2, 304.8)),
            blank("wire_connecter", Line(30.0)),
            metric("wire_connecter", "floor_plan", 50.0, Line(3000.0)),
            us("wire_connecter", "floor_plan", 48.0, Line(2438.4)),
            us("wire_connecter", "crime_scene", 50.0, Line(2438.4)),
            us("track_light", "floor_plan", 48.0, Box(2438.4, 152.4)),
            us("track_light", "crime_scene", 50.0, Box(2438.4, 152.4)),
            us("surface_ceiling_light", "floor_plan", 48.0, Box(304.8, 304.8)),
            us("surface_ceiling_light", "crime_scene", 50.0, Box(317.5, 317.5)),
        ],
    ),
    (
        "video-surveillance",
        &[
            blank("camera", Box(15.0, 10.0)),
            metric("camera", "security_access_plan", 50.0, Box(750.0, 500.0)),
            us("camera", "security_access_plan", 48.0, Box(457.2, 304.8)),
            blank("wire_connecter", Line(30.0)),
            metric("wire_connecter", "security_access_plan", 50.0, Line(3000.0)),
        ],
    ),
    ("alarm-access-control", symbol_rows!("card_access", "security_access_plan", 304.8)),
    ("initiation-annunciation", symbol_rows!("multiplex_panel", "security_access_plan", 304.8)),
    ("hvac-equipment", symbol_rows!("rotary_pump", "hvac_plan", 457.2)),
    ("pipes-1", pipe_rows!("crossings")),
    ("pipes-2", pipe_rows!("butt_welds")),
    ("valves-1", valve_rows!()),
    ("valves-2", valve_rows!()),
    (
        "points-of-interest",
        &[
            blank("you_are_here", Box(12.0, 20.0)),
            us("you_are_here", "floor_plan", 48.0, Box(609.6, 963.17)),
            us("you_are_here", "crime_scene", 50.0, Box(635.0, 1003.3)),
            us("you_are_here", "site_plan", 120.0, Box(1524.0, 2407.92)),
            blank("telephone", Box(12.0, 20.0)),
            us("telephone", "floor_plan", 48.0, Box(609.6, 963.17)),
            us("telephone", "crime_scene", 50.0, Box(323.85, 431.8)).noted(Note::Unexplained),
            us("telephone", "site_plan", 120.0, Box(1524.0, 2407.92)),
        ],
    ),
    (
        "hvac-controls",
        &[blank("power_connection", Line(7.07)), metric("power_connection", "hvac_control_logic", 1.0, Line(108.55)).noted(Note::Unexplained)],
    ),
    (
        "hvac-controls-equipment",
        &[blank("duct", Line(100.0)), metric("duct", "hvac_control_logic", 1.0, Line(100.0)), us("duct", "hvac_control_logic", 1.0, Line(101.6))],
    ),
    (
        "dimensioning-architectural",
        &[
            us("horizontal-baseline", "floor_plan", 48.0, Width(1219.2)),
            us("horizontal-baseline", "site_plan", 120.0, Width(3048.0)),
            us("centerline", "floor_plan", 48.0, Box(0.0, 0.0)),
            us("centerline", "site_plan", 120.0, Box(0.0, 0.0)),
            us("room-measure", "floor_plan", 48.0, Box(2400.0, 2400.0)),
            us("room-measure", "site_plan", 120.0, Box(6000.0, 6000.0)),
        ],
    ),
    (
        "dimensioning-engineering",
        &[us("room-measure", "crime_scene", 50.0, Box(2540.0, 2540.0)), us("room-measure", "floor_plan", 48.0, Box(2438.4, 2438.4))],
    ),
    (
        "rack-equipment",
        rack_rows! {
            "rack": Box(533.4, 1981.9), inches(21.0, 78.0);
            "cabinet": Box(584.2, 1981.9), inches(23.0, 78.0);
            "server": Box(482.6, 355.6), inches(19.0, 14.0);
            "router-2": Box(482.6, 355.6), inches(19.0, 14.0);
            "cable-tray-spacer": Box(482.6, 222.25), inches(19.0, 8.75);
            "router-1": Box(482.6, 177.8), inches(19.0, 7.0);
            "raid-array": Box(482.6, 133.35), inches(19.0, 5.25);
            "switch": Box(482.6, 88.9), inches(19.0, 3.5);
            "standalone-file-storage": Box(482.6, 88.9), inches(19.0, 3.5);
            "tape-drive": Box(482.6, 88.9), inches(19.0, 3.5);
            "lcd-monitor": Box(482.6, 88.9), inches(19.0, 3.5);
            "bridge": Box(482.6, 88.9), inches(19.0, 3.5);
            "patch-panel": Box(482.6, 88.9), inches(19.0, 3.5);
            "power-supply-ups": Box(482.6, 88.9), inches(19.0, 3.5);
            "power-strip": Box(482.6, 44.45), inches(19.0, 1.75);
            "keyboard-tray": Box(482.6, 44.45), inches(19.0, 1.75);
            "shelf": Box(482.6, 44.45), inches(19.0, 1.75);
            "dimensioning-horizontal": Box(500.0, 140.0), inches(12.0, 3.0);
            "dimensioning-vertical": Box(500.0, 140.0), inches(12.0, 3.0);
        },
    ),
    (
        "me-fasteners-1",
        &[
            blank("hex-head", Box(15.0, 5.0)),
            metric("hex-head", "part_and_assembly_drawing", 10.0, Box(15.0, 5.0)),
            us("hex-head", "part_and_assembly_drawing", 4.0, inches(0.75, 0.25)),
        ],
    ),
    (
        "me-springs-bearings",
        &[
            blank("helical-spring", Box(30.0, 40.0)),
            metric("helical-spring", "part_and_assembly_drawing", 10.0, Box(30.0, 40.0)),
            us("helical-spring", "part_and_assembly_drawing", 4.0, inches(1.0, 1.5)),
        ],
    ),
    (
        "me-welding-symbols",
        &[
            blank("fillet", Box(5.0, 5.0)),
            metric("fillet", "part_and_assembly_drawing", 10.0, Box(50.0, 50.0)),
            us("fillet", "part_and_assembly_drawing", 4.0, inches(1.0, 1.0)),
        ],
    ),
    (
        "me-gdt",
        &[
            blank("1-datum-frame", Box(35.0, 5.0)),
            metric("1-datum-frame", "part_and_assembly_drawing", 10.0, Box(350.0, 50.0)),
            us("1-datum-frame", "part_and_assembly_drawing", 4.0, inches(6.0, 1.0)),
        ],
    ),
];

/// A size the tester measured on a page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Measured {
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

/// The page a measured drop was made on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Page {
    /// The tester's blank metric drawing at 1:1, with no template: the blank-page sizes of the per-stencil specs' M5.
    Blank,
    /// The page of a built-in template (its id) of the measured unit variant, its first page.
    Template(&'static str),
}

/// What a measured size says beyond itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Note {
    /// A drop the scale explains.
    Plain,
    /// A master that sizes itself from its data stopped at a least size of its data on a page beyond the range: DiaCraft's master does not copy that state.
    LeastSize,
    /// No scale explains the size (the US Telephone on the crime-scene page, the Power connection on the control-logic page): kept as the context's, and open.
    Unexplained,
}

impl Measured {
    /// A plain measurement.
    const fn at(master: &'static str, units: Units, page: Page, denominator: f64, extent: Extent) -> Measured {
        Measured { master, units, page, denominator, extent, note: Note::Plain }
    }

    /// The measurement with its note.
    const fn noted(self, note: Note) -> Measured {
        Measured { note, ..self }
    }
}

impl Extent {
    /// The lengths the extent gives, in millimetres, as `(width, height)`; `None` where it gives none.
    pub(super) fn sides(self) -> (Option<f64>, Option<f64>) {
        match self {
            Extent::Box(w, h) => (Some(w), Some(h)),
            Extent::Line(l) | Extent::Width(l) => (Some(l), None),
        }
    }

    /// The extent with each length times `k`.
    pub(super) fn times(self, k: f64) -> Extent {
        match self {
            Extent::Box(w, h) => Extent::Box(w * k, h * k),
            Extent::Line(l) => Extent::Line(l * k),
            Extent::Width(w) => Extent::Width(w * k),
        }
    }
}

/// The measured sizes of the stencil of `row`: none for a stencil no page was measured for.
pub(super) fn measured_of(row: &StencilScale) -> &'static [Measured] {
    MEASURED.iter().find(|(stencil, _)| *stencil == row.stencil).map_or(&[], |(_, sizes)| sizes)
}

/// Inches as millimetres.
const fn inches(w: f64, h: f64) -> Extent {
    Box(w * 25.4, h * 25.4)
}

/// A measurement on the blank metric page at 1:1 (M5).
const fn blank(master: &'static str, extent: Extent) -> Measured {
    Measured::at(master, M, Blank, 1.0, extent)
}

/// A metric measurement on a template's page.
const fn metric(master: &'static str, template: &'static str, denominator: f64, extent: Extent) -> Measured {
    Measured::at(master, M, Template(template), denominator, extent)
}

/// A US measurement on a template's page.
const fn us(master: &'static str, template: &'static str, denominator: f64, extent: Extent) -> Measured {
    Measured::at(master, U, Template(template), denominator, extent)
}
