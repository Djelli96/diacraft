//! **The statistical charts** (S-R4, S-R7): pies, donuts and their halves, a pie slice, bars of one
//! and of several values, two ready bar charts and an abstract world map. The pies and donuts are drawn with the Business visual family's pie builder
//! (`family_business_visual::charting`: [`wedge`], [`ring_wedge`], [`slice_of`], [`on_circle`]).
//!
//! * S-R7: a chart's geometry reads its data rows, so a value typed in `Data 1` (to `Data 3`) redraws it; each row is a share of the
//!   whole from 0 to 1 (`25%`), and a share past the whole is held to it. A pie's and a donut's shares run clockwise from the top; a half chart's from its
//!   left over the top to its right. A chart of several values lays its shares one after the other in their order.
//! * S-R4, h085: a share handle stands where its share ends, on the outer circle or at the end
//!   of the bar. A handle whose drag the reference showed changing the data or the members writes the data rows in one step (the share it ends whole per
//!   cents, the next share what is left of the two), and the chart follows; a handle with no such effect (a multi-data chart's second handle) takes the
//!   generic rule.
//! * S-R7: "a donut has a second handle, Convert to Pie, that closes the hole": a donut's hole is as wide as its Convert to Pie handle
//!   says, from the middle; dragged to the middle, the hole closes and the donut is a pie (h085: top H1 → control + members).
//! * M11: the shares show their per cents in words; Percentage Label Off and On hide and show them (`User.PercentLabel`, a choice of the
//!   two rows, one undo step each). What Show/Hide Text does is not known: its row stays greyed.
//! * S-R7, M11: Pie Slice is a one-dimensional wedge from its begin, as wide as its `Data 1` of a whole turn; Add 1% grows it by one per
//!   cent (at most the whole turn), and its handle at the wedge's far edge writes `Data 1` (h085: label + data).
//! * **CHART-3D-1** (M18): a 3-D bar is DiaCraft's one depth effect: a front face, a top and a side, lighter and darker.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SheetRef};
use serde_json::{Value as Json, json};

use super::kit::{self, GROUP, Look};
use crate::draw::Problem;
use crate::draw::actions::{Behaviour, Handler, Literal, Local};
use crate::draw::sheet::{Write, apply};
use crate::sheetview::Target;
use crate::stencil::family_business_visual::charting::{on_circle, ring_wedge, slice_of, wedge};
use crate::stencil::family_general::figure::{E, Facts, Member, Path, Pen, f, h, w};
use crate::stencil::meta::ActionRow;
use crate::stencil::number_text;

/// The id of Pie Slice, the one one-dimensional chart.
pub(crate) const PIE_SLICE: &str = "statistical-infographic.pie-slice";

/// The menu of a chart (M11): the two label items choose `User.PercentLabel`, On checked on drop; Show/Hide Text is greyed.
pub(crate) static LABEL_ACTIONS: [ActionRow; 3] = [
    ActionRow::new("LabelOff", "Percentage Label Off").does(Behaviour::Choose { cell: Local::User("PercentLabel"), value: Literal::Bool(false) }),
    ActionRow::new("LabelOn", "Percentage Label On")
        .checked()
        .does(Behaviour::Choose { cell: Local::User("PercentLabel"), value: Literal::Bool(true) }),
    ActionRow::new("ShowHideText", "Show/Hide Text"),
];

/// The menu of Pie Slice (M11): Add 1%, the label items, Show/Hide Text greyed, and the hidden Reset, whose effect is not known.
pub(crate) static SLICE_ACTIONS: [ActionRow; 5] = [
    ActionRow::new("AddOnePercent", "Add 1%").does(Behaviour::Run(ADD_ONE_PER_CENT)),
    ActionRow::new("LabelOff", "Percentage Label Off").does(Behaviour::Choose { cell: Local::User("PercentLabel"), value: Literal::Bool(false) }),
    ActionRow::new("LabelOn", "Percentage Label On")
        .checked()
        .does(Behaviour::Choose { cell: Local::User("PercentLabel"), value: Literal::Bool(true) }),
    ActionRow::new("ShowHideText", "Show/Hide Text"),
    ActionRow::new("Reset", "Reset").hidden(),
];

/// Add 1% of Pie Slice.
pub(crate) const ADD_ONE_PER_CENT: Handler = Handler { word: "add_one_per_cent", run: add_one_per_cent };

/// How a chart is laid out round its middle.
#[derive(Clone, Copy, PartialEq)]
enum Round {
    /// A whole turn from the top, clockwise.
    Whole,
    /// Half a turn from the left over the top.
    Half,
}

impl Round {
    /// The turn the shares start at and the turn they cover.
    fn span(self) -> (f64, f64) {
        match self {
            Round::Whole => (0.0, 1.0),
            Round::Half => (-0.25, 0.5),
        }
    }
}

/// What a round chart is: how many shares, whole or half, and where its hole's handle is (`None` for a pie).
struct RoundChart {
    shares: usize,
    round: Round,
    /// The handle (from 0) whose place sets the hole, and whether it stands right of the middle.
    hole: Option<(usize, bool)>,
}

fn round_chart(id: &str) -> Option<RoundChart> {
    let (shares, round, hole) = match id.strip_prefix("statistical-infographic.")? {
        "pie-chart" => (1, Round::Whole, None),
        "semi-pie-chart" => (1, Round::Half, None),
        "donut-and-pie-chart" | "donut-and-pie-chart-2" => (1, Round::Whole, Some((0, false))),
        "semi-donut-and-pie-chart" | "semi-donut-and-pie-chart-2" => (1, Round::Half, Some((0, true))),
        "multi-data-donut-and-pie-chart" | "multi-data-semi-donut-and-pie-chart" => {
            let round = if id.contains("semi") { Round::Half } else { Round::Whole };
            (3, round, Some((2, false)))
        }
        _ => return None,
    };
    Some(RoundChart { shares, round, hole })
}

/// The text size of the values written inside a narrow bar, in points.
const NARROW_PT: f64 = 9.0;

const SHARE_NAMES: [&str; 3] = ["Share 1", "Share 2", "Share 3"];
const LABEL_NAMES: [&str; 3] = ["Label 1", "Label 2", "Label 3"];

/// The colour of share `k` of a chart (from 0): the highlight for the first; the next shares in tints of it; the rest of a one-value chart in the light tint.
fn share_colour(k: usize, of: usize) -> String {
    match (k, of) {
        (0, _) => kit::highlight(),
        (_, 1) => kit::light(),
        (1, _) => kit::tint(1, 40),
        _ => kit::tint(1, 70),
    }
}

/// The turn share `k` of a round chart ends at, as a formula of the group (`User.B1` …).
const BOUNDS: [&str; 3] = ["B1", "B2", "B3"];

/// A member over the whole box of the group, drawing `paths`.
fn whole(name: &'static str, paths: Vec<Path>) -> Member {
    kit::framed(name, [format!("{GROUP}!Width*0.5"), format!("{GROUP}!Height*0.5"), format!("{GROUP}!Width"), format!("{GROUP}!Height")], paths)
}

/// A label member over the box `frame` (formulas of the group) showing share `row` in per cents, hidden with the labels.
fn label(look: &mut Look, pen: &mut Pen, name: &'static str, frame: [String; 4], row: &str) {
    let member = kit::framed(name, frame, vec![kit::unpainted()])
        .cell("HideText", diacraft_doc::Cell::with_formula(&format!("NOT({GROUP}!User.PercentLabel)"), None))
        .cell("LeftMargin", kit::points(0.0))
        .cell("RightMargin", kit::points(0.0));
    let shown = look.per_cent_shown(row);
    look.field(pen.members.len(), kit::per_cent_text(&kit::share_of(row)), shown);
    pen.member(member.text_size(look.text_pt));
}

/// Draws a chart of the stencil.
pub(super) fn draw(facts: &'static Facts, pen: &mut Pen, look: &mut Look) {
    look.user("PercentLabel", "TRUE");
    if let Some(chart) = round_chart(facts.id) {
        return round(facts, &chart, pen, look);
    }
    match facts.id.strip_prefix("statistical-infographic.").unwrap_or("") {
        "pie-slice" => pie_slice(pen, look),
        "horizontal-bar" => horizontal_bar(pen, look),
        "multi-data-horizontal-bar" => multi_horizontal(pen, look),
        "vertical-bar" => vertical_bar(pen, look),
        "multi-data-vertical-bar" => multi_vertical(pen, look),
        "3d-vertical-bar" => bar_3d(pen, look, 1),
        "3d-multi-data-vertical-bar" => bar_3d(pen, look, 3),
        "vertical-bar-data-representation-chart" => data_chart(pen, true),
        "horizontal-bar-data-representation-chart" => data_chart(pen, false),
        "abstract-world-map" => world_map(pen),
        _ => {}
    }
}

/// A pie, a donut or a half of one.
fn round(facts: &Facts, chart: &RoundChart, pen: &mut Pen, look: &mut Look) {
    let (start, span) = chart.round.span();
    // The turn each share ends at: the shares one after the other, the whole held to the chart's span.
    let mut before = number_text(start);
    for (k, bound) in BOUNDS.iter().copied().take(chart.shares).enumerate() {
        let row = format!("Data{}", k + 1);
        look.user(bound, format!("MIN({},{before}+{}*{})", number_text(start + span), number_text(span), kit::own_share(&row)));
        before = format!("User.{bound}");
    }
    let end = number_text(start + span);
    // The hole: the share of the outer circle its handle leaves, from the middle.
    if let Some((at, right)) = chart.hole {
        let x = pen.hx(at);
        let hole = if right { format!("2*{x}/Width-1") } else { format!("1-2*{x}/Width") };
        look.user("Hole", format!("MAX(0,MIN(0.9,{hole}))"));
        let _ = facts;
    }
    let inner = chart.hole.map(|_| format!("MAX({GROUP}!User.Hole,0.0005)"));
    let from = |k: usize| if k == 0 { number_text(start) } else { format!("{GROUP}!User.{}", BOUNDS[k - 1]) };
    let paths_of = |a: &str, b: &str| match &inner {
        Some(inner) => ring_wedge(a, b, inner),
        None => wedge(a, b),
    };
    for k in 0..chart.shares {
        let to = format!("{GROUP}!User.{}", BOUNDS[k]);
        let member = whole(SHARE_NAMES[k], vec![paths_of(&from(k), &to)]);
        pen.member(kit::filled(member, &share_colour(k, chart.shares)));
    }
    if chart.shares == 1 {
        let rest = whole("Rest", vec![paths_of(&format!("{GROUP}!User.B1"), &end)]);
        pen.member(kit::filled(rest, &kit::light()));
    }
    // The labels: a donut's value in its middle, a pie's on its share; several shares each on its own.
    for k in 0..chart.shares {
        let middle = format!("(({})+({GROUP}!User.{}))/2", from(k), BOUNDS[k]);
        let r = if inner.is_some() && chart.shares == 1 { "0".to_owned() } else { "0.62".to_owned() };
        let r = if inner.is_some() && chart.shares > 1 { format!("(1+{GROUP}!User.Hole)/2") } else { r };
        let angle = format!("(PI()/2-2*PI()*({middle}))");
        let (cx, cy) = if r == "0" {
            (format!("{GROUP}!Width*0.5"), format!("{GROUP}!Height*{}", if chart.round == Round::Half { "0.6" } else { "0.5" }))
        } else {
            (format!("{GROUP}!Width*(0.5+0.5*{r}*COS{angle})"), format!("{GROUP}!Height*(0.5+0.5*{r}*SIN{angle})"))
        };
        let frame = [cx, cy, format!("{GROUP}!Width*0.3"), format!("{GROUP}!Height*0.14")];
        label(look, pen, LABEL_NAMES[k], frame, &format!("Data{}", k + 1));
    }
    // The share handles stand where their shares end, on the outer circle.
    let first = chart.hole.map_or(0, |(at, _)| if at == 0 { 1 } else { 0 });
    // A chart of several shares has a handle at each share's end but the last, which is the chart's end.
    let handles = if chart.shares > 1 { chart.shares - 1 } else { 1 };
    for (k, bound) in BOUNDS.iter().copied().take(handles).enumerate() {
        let (x, y) = on_circle(&format!("User.{bound}"));
        pen.handle_at(first + k, x, y);
    }
}

/// The handles of a round chart that write its data (the measured ones), by place from 0, and the share each ends.
fn share_handle(id: &str, at: usize) -> Option<usize> {
    let ok = match id.strip_prefix("statistical-infographic.")? {
        "pie-chart" | "semi-pie-chart" => at == 0,
        "donut-and-pie-chart" | "donut-and-pie-chart-2" | "semi-donut-and-pie-chart" | "semi-donut-and-pie-chart-2" => at == 1,
        "multi-data-donut-and-pie-chart" => at == 0,
        "multi-data-semi-donut-and-pie-chart" => at <= 1,
        _ => false,
    };
    if !ok {
        return None;
    }
    Some(match id {
        "statistical-infographic.donut-and-pie-chart"
        | "statistical-infographic.donut-and-pie-chart-2"
        | "statistical-infographic.semi-donut-and-pie-chart"
        | "statistical-infographic.semi-donut-and-pie-chart-2" => 0,
        _ => at,
    })
}

/// A rounded bar over the box `(x0, y0)` to `(x1, y1)` of a member, its ends round.
fn rounded_bar() -> Path {
    crate::stencil::family_business_visual::kit::rounded(0.0, 0.0, 1.0, 1.0, 0.5)
}

/// A member over the part of the group's width from `a` to `b` (formulas, shares of the width) and its whole height.
fn across(name: &'static str, a: &str, b: &str, paths: Vec<Path>) -> Member {
    kit::framed(
        name,
        [
            format!("{GROUP}!Width*(({a})+({b}))/2"),
            format!("{GROUP}!Height*0.5"),
            format!("MAX({GROUP}!Width*(({b})-({a})),0.0001)"),
            format!("{GROUP}!Height"),
        ],
        paths,
    )
}

/// A member over the part of the group's height from `a` to `b` (formulas, shares of the height), between the shares `x0` and `x1` of its width.
fn upward(name: &'static str, (x0, x1): (f64, f64), a: &str, b: &str, paths: Vec<Path>) -> Member {
    kit::framed(
        name,
        [
            format!("{GROUP}!Width*{}", number_text((x0 + x1) / 2.0)),
            format!("{GROUP}!Height*(({a})+({b}))/2"),
            format!("{GROUP}!Width*{}", number_text(x1 - x0)),
            format!("MAX({GROUP}!Height*(({b})-({a})),0.0001)"),
        ],
        paths,
    )
}

/// The Horizontal Bar: a rounded track, its fill to the share, and the per cents on the fill.
fn horizontal_bar(pen: &mut Pen, look: &mut Look) {
    let s = kit::share_of("Data1");
    pen.member(kit::filled(whole("Track", vec![rounded_bar()]), &kit::light()));
    pen.member(kit::filled(across("Fill", "0", &s, vec![rounded_bar()]), &kit::highlight()));
    label(
        look,
        pen,
        "Label",
        [format!("{GROUP}!Width*MAX({s},0.1)/2"), format!("{GROUP}!Height*0.5"), format!("{GROUP}!Width*0.16"), format!("{GROUP}!Height")],
        "Data1",
    );
    pen.handle_at(0, f(format!("Width*{}", kit::own_share("Data1"))), h(0.0));
}

/// The ends of the three parts of a multi-data bar: the first share, the first two, and the whole, as formulas of a member.
fn ends() -> [String; 3] {
    let (a, b, c) = (kit::share_of("Data1"), kit::share_of("Data2"), kit::share_of("Data3"));
    [a.clone(), format!("MIN(1,{a}+{b})"), format!("MIN(1,{a}+{b}+{c})")]
}

/// The Multi-Data Horizontal Bar: three tinted parts in their order across the bar, each with its per cents.
fn multi_horizontal(pen: &mut Pen, look: &mut Look) {
    let ends = ends();
    let starts = ["0".to_owned(), ends[0].clone(), ends[1].clone()];
    for k in 0..3 {
        let member = across(SHARE_NAMES[k], &starts[k], &ends[k], vec![kit::rect(0.0, 0.0, 1.0, 1.0)]);
        pen.member(kit::filled(member, &share_colour(k, 3)));
    }
    for k in 0..3 {
        let middle = format!("(({})+({}))/2", starts[k], ends[k]);
        label(
            look,
            pen,
            LABEL_NAMES[k],
            [format!("{GROUP}!Width*{middle}"), format!("{GROUP}!Height*0.5"), format!("{GROUP}!Width*0.2"), format!("{GROUP}!Height")],
            &format!("Data{}", k + 1),
        );
    }
    let (a, b) = (kit::own_share("Data1"), kit::own_share("Data2"));
    pen.handle_at(0, f(format!("Width*{a}")), h(0.0));
    pen.handle_at(1, f(format!("Width*MIN(1,{a}+{b})")), h(0.0));
}

/// The Vertical Bar: an upright track, its fill from the bottom to the share, and the per cents above the fill.
fn vertical_bar(pen: &mut Pen, look: &mut Look) {
    let s = kit::share_of("Data1");
    pen.member(kit::filled(upward("Track", (0.2, 0.8), "0", "1", vec![kit::rect(0.0, 0.0, 1.0, 1.0)]), &kit::light()));
    pen.member(kit::filled(upward("Fill", (0.2, 0.8), "0", &s, vec![kit::rect(0.0, 0.0, 1.0, 1.0)]), &kit::highlight()));
    label(
        look,
        pen,
        "Label",
        [format!("{GROUP}!Width*0.5"), format!("{GROUP}!Height*MIN({s}+0.045,0.955)"), format!("{GROUP}!Width"), format!("{GROUP}!Height*0.088")],
        "Data1",
    );
    pen.handle_at(0, w(0.2), f(format!("Height*{}", kit::own_share("Data1"))));
}

/// The Multi-Data Vertical Bar: three tinted parts from the top down, each with its per cents.
fn multi_vertical(pen: &mut Pen, look: &mut Look) {
    let ends = ends();
    let tops = ["1".to_owned(), format!("1-{}", ends[0]), format!("1-{}", ends[1])];
    let bottoms = [format!("1-{}", ends[0]), format!("1-{}", ends[1]), format!("1-{}", ends[2])];
    for k in 0..3 {
        let member = upward(SHARE_NAMES[k], (0.0, 1.0), &bottoms[k], &tops[k], vec![kit::rect(0.0, 0.0, 1.0, 1.0)]);
        pen.member(kit::filled(member, &share_colour(k, 3)));
    }
    // The bar is narrow: its values are written smaller than its own words, so that a value stays on one line inside it.
    let words = look.text_pt;
    look.text_pt = NARROW_PT;
    for k in 0..3 {
        let middle = format!("(({})+({}))/2", bottoms[k], tops[k]);
        label(
            look,
            pen,
            LABEL_NAMES[k],
            [format!("{GROUP}!Width*0.5"), format!("{GROUP}!Height*{middle}"), format!("{GROUP}!Width"), format!("{GROUP}!Height*0.06")],
            &format!("Data{}", k + 1),
        );
    }
    look.text_pt = words;
    let (a, b) = (kit::own_share("Data1"), kit::own_share("Data2"));
    pen.handle_at(0, w(0.0), f(format!("Height*(1-MIN(1,{a}+{b}))")));
    pen.handle_at(1, w(0.0), f(format!("Height*(1-{a})")));
}

/// One box of DiaCraft's depth effect (CHART-3D-1) over the part of the column from `a` to `b` (shares of the column's height below its top's depth): the
/// front face, its top, lighter, and its side, darker.
fn block(pen: &mut Pen, names: [&'static str; 3], a: &str, b: &str, colour: &str) {
    // The depth is a quarter of the column's width; the faces stand in the column's height less that depth.
    let depth = format!("{GROUP}!Width*0.25");
    let tall = format!("({GROUP}!Height-{depth})");
    let (lo, hi) = (format!("{tall}*({a})"), format!("{tall}*({b})"));
    let front = kit::framed(
        names[0],
        [format!("{GROUP}!Width*0.375"), format!("({lo}+{hi})/2"), format!("{GROUP}!Width*0.75"), format!("MAX({hi}-{lo},0.0001)")],
        vec![kit::rect(0.0, 0.0, 1.0, 1.0)],
    );
    let side = kit::framed(
        names[1],
        [format!("{GROUP}!Width*0.875"), format!("({lo}+{hi}+{depth})/2"), format!("{GROUP}!Width*0.25"), format!("MAX({hi}-{lo},0)+{depth}")],
        vec![Path::polygon(vec![(E::N(0.0), E::N(0.0)), (w(1.0), f("Width")), (w(1.0), h(1.0)), (E::N(0.0), f("Height-Width*1"))])],
    );
    let top = kit::framed(
        names[2],
        [format!("{GROUP}!Width*0.5"), format!("{hi}+{depth}/2"), format!("{GROUP}!Width"), depth.clone()],
        vec![kit::poly(&[(0.0, 0.0), (0.75, 0.0), (1.0, 1.0), (0.25, 1.0)])],
    );
    pen.member(kit::filled(front, colour));
    pen.member(kit::filled(side, &format!("SHADE({colour},30)")));
    pen.member(kit::filled(top, &format!("TINT({colour},35)")));
}

/// The 3D Vertical Bar (one value: an empty column and its fill from the bottom) and the 3D Multi-Data Vertical Bar (three parts from the top down).
fn bar_3d(pen: &mut Pen, look: &mut Look, values: usize) {
    if values == 1 {
        let s = kit::share_of("Data1");
        block(pen, ["Column", "Column side", "Column top"], &s, "1", &kit::light());
        block(pen, ["Fill", "Fill side", "Fill top"], "0", &s, &kit::highlight());
        label(
            look,
            pen,
            "Label",
            [
                format!("{GROUP}!Width*0.375"),
                format!("({GROUP}!Height-{GROUP}!Width*0.25)*{s}/2"),
                format!("{GROUP}!Width*0.75"),
                format!("{GROUP}!Height*0.06"),
            ],
            "Data1",
        );
        pen.handle_at(0, w(1.0), f(format!("(Height-Width*0.25)*{}", kit::own_share("Data1"))));
        return;
    }
    let ends = ends();
    let tops = ["1".to_owned(), format!("1-{}", ends[0]), format!("1-{}", ends[1])];
    let bottoms = [format!("1-{}", ends[0]), format!("1-{}", ends[1]), format!("1-{}", ends[2])];
    const PARTS: [[&str; 3]; 3] =
        [["Part 1", "Part 1 side", "Part 1 top"], ["Part 2", "Part 2 side", "Part 2 top"], ["Part 3", "Part 3 side", "Part 3 top"]];
    for k in (0..3).rev() {
        block(pen, PARTS[k], &bottoms[k], &tops[k], &share_colour(k, 3));
    }
    for k in 0..3 {
        let middle = format!("(({})+({}))/2", bottoms[k], tops[k]);
        label(
            look,
            pen,
            LABEL_NAMES[k],
            [
                format!("{GROUP}!Width*0.375"),
                format!("({GROUP}!Height-{GROUP}!Width*0.25)*{middle}"),
                format!("{GROUP}!Width*0.75"),
                format!("{GROUP}!Height*0.06"),
            ],
            &format!("Data{}", k + 1),
        );
    }
    let (a, b) = (kit::own_share("Data1"), kit::own_share("Data2"));
    pen.handle_at(0, w(1.0), f(format!("(Height-Width*0.25)*(1-MIN(1,{a}+{b}))")));
    pen.handle_at(1, w(1.0), f(format!("(Height-Width*0.25)*(1-{a})")));
}

/// Pie Slice: the wedge of the shared builder, as wide as `Data 1` of a whole turn, its per cents in its middle and its handle at its far edge.
fn pie_slice(pen: &mut Pen, look: &mut Look) {
    let angle = format!("2*PI()*{}", kit::own_share("Data1"));
    let (path, text) = slice_of(&angle, false);
    pen.path(path);
    for (name, formula) in text {
        pen.length(name, formula);
    }
    pen.handle_at(0, f(format!("Width*COS({angle})")), f(format!("Width*SIN({angle})")));
    let shown = look.per_cent_shown("Data1");
    look.field(0, kit::per_cent_text(&kit::own_share("Data1")), shown);
    look.own.push((CellAddr::direct("HideText"), diacraft_doc::Cell::with_formula("NOT(User.PercentLabel)", None)));
    look.own.push((CellAddr::direct("FillForegnd"), diacraft_doc::Cell::with_formula(&kit::highlight(), None)));
}

/// The two ready bar charts (M18): five bars on a base line (upright) or from a side line (level), with the range words of the reference's members.
fn data_chart(pen: &mut Pen, upright: bool) {
    const VALUES: [f64; 5] = [0.55, 0.8, 0.4, 0.95, 0.65];
    const BARS: [&str; 5] = ["Bar 1", "Bar 2", "Bar 3", "Bar 4", "Bar 5"];
    const LABELS: [&str; 5] = ["Label 1", "Label 2", "Label 3", "Label 4", "Label 5"];
    let (x0, y0) = if upright { (0.2, 0.08) } else { (0.2, 0.12) };
    pen.member(kit::part(
        "Axes",
        (x0, y0, 1.0, 1.0),
        vec![crate::stencil::family_business_visual::kit::polyline(&[(0.0, 1.0), (0.0, 0.0), (1.0, 0.0)])],
    ));
    for (k, value) in VALUES.iter().enumerate() {
        #[allow(clippy::cast_precision_loss, reason = "five bars")]
        let at = k as f64;
        let frame = if upright {
            let left = x0 + 0.04 + at * 0.16;
            (kit::tidy(left), y0, kit::tidy(left + 0.1), kit::tidy(y0 + (1.0 - y0 - 0.04) * value))
        } else {
            let top = 1.0 - 0.04 - at * 0.17;
            (x0, kit::tidy(top - 0.1), kit::tidy(x0 + (1.0 - x0 - 0.04) * value), kit::tidy(top))
        };
        pen.member(kit::painted(BARS[k], frame, vec![kit::rect(0.0, 0.0, 1.0, 1.0)], &kit::tint(1 + k % 6, 0)));
        if !upright {
            pen.member(kit::words(kit::part(LABELS[k], (0.0, frame.1, x0 - 0.01, frame.3), vec![kit::unpainted()]), LABELS[k], 10.0));
        }
    }
    let (zero, top) = if upright {
        ((0.0, 0.0, x0 - 0.01, 0.12), (0.0, 0.9, x0 - 0.01, 1.0))
    } else {
        ((x0 - 0.08, 0.0, x0 + 0.12, y0 - 0.01), (0.84, 0.0, 1.0, y0 - 0.01))
    };
    pen.member(kit::words(kit::part("Range 0", zero, vec![kit::unpainted()]), "Range 0", 10.0));
    pen.member(kit::words(kit::part("Range n", top, vec![kit::unpainted()]), "Range n", 10.0));
}

/// The Abstract World Map (M18): six simplified land shapes of DiaCraft's own, each a member that takes its own colour.
fn world_map(pen: &mut Pen) {
    type Land = (&'static str, (f64, f64, f64, f64), &'static [(f64, f64)]);
    const LANDS: [Land; 6] = [
        (
            "North America",
            (0.02, 0.5, 0.3, 0.98),
            &[(0.1, 0.9), (0.55, 1.0), (1.0, 0.85), (0.8, 0.55), (0.6, 0.3), (0.45, 0.0), (0.35, 0.25), (0.0, 0.55)],
        ),
        ("South America", (0.2, 0.02, 0.36, 0.48), &[(0.1, 1.0), (0.7, 0.95), (1.0, 0.7), (0.65, 0.3), (0.4, 0.0), (0.2, 0.45), (0.0, 0.8)]),
        ("Europe", (0.43, 0.62, 0.58, 0.95), &[(0.1, 0.6), (0.4, 1.0), (0.9, 0.9), (1.0, 0.5), (0.7, 0.1), (0.3, 0.0), (0.0, 0.2)]),
        ("Africa", (0.42, 0.1, 0.62, 0.6), &[(0.0, 0.85), (0.4, 1.0), (0.85, 0.9), (1.0, 0.55), (0.7, 0.2), (0.5, 0.0), (0.35, 0.3), (0.1, 0.55)]),
        ("Asia", (0.58, 0.45, 0.98, 0.98), &[(0.0, 0.5), (0.2, 0.95), (0.6, 1.0), (1.0, 0.8), (0.9, 0.35), (0.6, 0.0), (0.35, 0.2), (0.1, 0.15)]),
        ("Australia", (0.78, 0.05, 0.96, 0.32), &[(0.0, 0.5), (0.3, 0.95), (0.8, 1.0), (1.0, 0.55), (0.75, 0.0), (0.2, 0.05)]),
    ];
    for (k, (name, frame, outline)) in LANDS.iter().enumerate() {
        pen.member(kit::painted(name, *frame, vec![kit::poly(outline)], &kit::tint(1 + k % 6, 0)));
    }
}

/// A number a cell of the shape `id` works out to.
fn number(doc: &Document, page: u32, id: u32, addr: &CellAddr) -> Option<f64> {
    let at = doc.find_shape(Owner::Page(page), id)?;
    Resolver::new(doc).resolve(&SheetRef::Shape(at), addr)?.value.cell?.value.as_ref()?.number()
}

/// The place (from 0) of a handle a drag names: `Row_<n>` or the place itself.
fn place_of(row: &str) -> Option<usize> {
    row.strip_prefix("Row_").and_then(|n| n.parse::<usize>().ok()).and_then(|n| n.checked_sub(1)).or_else(|| row.parse::<usize>().ok())
}

/// A share in whole per cents, held to 0 to 1.
fn whole_per_cent(share: f64) -> f64 {
    if share.is_finite() { (share.clamp(0.0, 1.0) * 100.0).round() / 100.0 } else { 0.0 }
}

/// The text of a share as a per cent a formula writes (`25%`).
fn per_cent(share: f64) -> String {
    format!("{}%", number_text((share * 100.0).round()))
}

/// The drag law of a chart's handle: the writes of the data rows, or `None` for the generic rule.
pub(super) fn drag_writes(facts: &Facts, doc: &Document, page: u32, id: u32, row: &str, delta: (f64, f64)) -> Option<Json> {
    let at = place_of(row)?;
    let next = at.checked_add(1)?;
    let cell = |name: &str| number(doc, page, id, &CellAddr::direct(name));
    let handle = |axis: &str| number(doc, page, id, &CellAddr::in_row("Control", None, RowKey::name(format!("Row_{next}").as_str()), axis));
    let (hx, hy) = (handle("X")? + delta.0, handle("Y")? + delta.1);
    let (width, height) = (cell("Width")?, cell("Height")?);
    let data = |k: usize| {
        number(doc, page, id, &CellAddr::in_row("Property", None, RowKey::name(format!("Data{k}").as_str()), "Value")).unwrap_or(0.0).clamp(0.0, 1.0)
    };
    let write = |k: usize, share: f64| json!({"page": page, "id": id, "cell": format!("Prop.Data{k}"), "formula": per_cent(share)});
    let short = facts.id.strip_prefix("statistical-infographic.")?;
    if let Some(chart) = round_chart(facts.id) {
        let share = share_handle(facts.id, at)?;
        let (start, span) = chart.round.span();
        // The turn of the point, clockwise from the top, from -0.5 to 0.5, and for a whole chart from 0 to 1.
        let turn = (std::f64::consts::FRAC_PI_2 - (hy - height / 2.0).atan2(hx - width / 2.0)) / std::f64::consts::TAU;
        let mut turn = turn - turn.round();
        if chart.round == Round::Whole && turn < 0.0 {
            turn += 1.0;
        }
        let ended = whole_per_cent((turn - start) / span);
        return Some(if chart.shares == 1 { super::pictogram::share_writes(page, id, ended) } else { boundary(share, ended, &data, &write) });
    }
    match (short, at) {
        ("pie-slice", 0) => {
            let mut turn = hy.atan2(hx) / std::f64::consts::TAU;
            if turn < 0.0 {
                turn += 1.0;
            }
            Some(json!({"writes": [write(1, whole_per_cent(turn))]}))
        }
        ("horizontal-bar", 0) => Some(super::pictogram::share_writes(page, id, whole_per_cent(hx / width))),
        ("vertical-bar", 0) => Some(super::pictogram::share_writes(page, id, whole_per_cent(hy / height))),
        ("3d-vertical-bar", 0) => Some(super::pictogram::share_writes(page, id, whole_per_cent(hy / (height - width * 0.25)))),
        ("multi-data-horizontal-bar", 0 | 1) => Some(boundary(at, whole_per_cent(hx / width), &data, &write)),
        // The first handle of the upright multi-data bars ends the first two shares (from the top), the second the first.
        ("multi-data-vertical-bar", 0) => Some(boundary(1, whole_per_cent(1.0 - hy / height), &data, &write)),
        ("3d-multi-data-vertical-bar", 0 | 1) => Some(boundary(1 - at, whole_per_cent(1.0 - hy / (height - width * 0.25)), &data, &write)),
        _ => None,
    }
}

/// The writes that move the end of the first `k + 1` shares of three to `ended` (a share of the whole): the share before keeps its start, the next one takes
/// what the move leaves, and the end of the others stays.
fn boundary(k: usize, ended: f64, data: &dyn Fn(usize) -> f64, write: &dyn Fn(usize, f64) -> Json) -> Json {
    let (a, b) = (data(1), data(2));
    if k == 0 {
        let first = ended.min(a + b);
        json!({"writes": [write(1, first), write(2, whole_per_cent(a + b - first))]})
    } else {
        let end = ended.max(a);
        json!({"writes": [write(2, whole_per_cent(end - a)), write(3, whole_per_cent(1.0 - end))]})
    }
}

/// Add 1% of Pie Slice: `Data 1` one per cent more, at most the whole turn, in one step.
fn add_one_per_cent(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    let now = number(doc, page, id, &CellAddr::in_row("Property", None, RowKey::name("Data1"), "Value"))
        .ok_or_else(|| Problem::bad(format!("shape {id} has no Data 1 row to add one per cent to")))?;
    let next = whole_per_cent(now + 0.01);
    let write = Write {
        target: Target::Shape { id, page: Some(page), master: None },
        addr: CellAddr::in_row("Property", None, RowKey::name("Data1"), "Value"),
        text: per_cent(next),
        force: false,
    };
    apply(doc, &[write], true).map(|_| ())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    #[test]
    fn a_row_of_the_largest_whole_number_is_refused_without_a_panic() {
        let doc = diacraft_doc::Document::new_blank();
        let spec = crate::stencil::find_master("statistical-infographic.multi-data-horizontal-bar").unwrap();
        let (facts, _) = super::super::facts_of(spec).unwrap();
        let largest = usize::MAX.to_string();
        assert_eq!(place_of(&largest), Some(usize::MAX));
        assert!(drag_writes(facts, &doc, 1, 1, &largest, (0.0, 0.0)).is_none());
    }
}
