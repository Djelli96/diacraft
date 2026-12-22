//! The drawings of Timeline Shapes (S-R8 and M18): one master, many forms. A timeline draws the form its `Prop.TimelineType` names, a milestone
//! the marker its `Prop.MilestoneType` names and an interval the figure its `Prop.IntervalType` names, so that the menus that switch the form write one cell (ours). What a
//! drop and the configure command place beside a timeline (its interim marks and dates) is `crate::schedule::timeline`'s.

use diacraft_doc::Cell;

use super::build::{Figure, words_member};
use super::calendar::share_frame;
use super::spec::Extra;
use crate::stencil::MASTER_SHAPE_ID;
use crate::stencil::family_general::figure::{E, Facts, Member, Path, f, h, w};

/// Hidden unless the shape's list `row` holds `value`.
fn unless(row: &str, value: &str) -> String {
    format!("NOT(STRSAME(Prop.{row},\"{value}\"))")
}

/// The same, read from the group by a member.
fn unless_group(row: &str, value: &str) -> String {
    format!("NOT(STRSAME(Sheet.{MASTER_SHAPE_ID}!Prop.{row},\"{value}\"))")
}

/// A closed path through shares of a box.
fn shares(points: &[(f64, f64)]) -> Path {
    Path::shares(points)
}

/// An open polyline through shares of a box.
fn polyline(points: &[(f64, f64)]) -> Path {
    let mut rest = points.iter();
    let Some((x, y)) = rest.next() else { return Path::shares(&[]) };
    let mut path = Path::from(w(*x), h(*y));
    for (x, y) in rest {
        path = path.line(w(*x), h(*y));
    }
    path.open()
}

/// Draws the master `facts` names.
pub(super) fn draw(facts: &'static Facts, _: &'static Extra, fig: &mut Figure) {
    let kind = facts.id.strip_prefix("timeline.").unwrap_or(facts.id);
    if kind.ends_with("-timeline") {
        bar(fig, kind == "expanded-timeline");
    } else if kind.ends_with("-milestone") {
        milestone(fig);
    } else if kind.contains("-interval") {
        interval(fig);
    } else {
        match kind {
            "today-marker" => today(fig),
            "elapsed-time" => {
                fig.pen.member(Member {
                    frame: Some(share_frame((0.5, 0.5), (1.0, 1.0))),
                    ..Member::new("Band", vec![shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)])])
                });
                fig.text_member(words_member("Text"));
            }
            "interim" => {
                fig.pen.member(Member::new("Mark", vec![polyline(&[(0.5, 0.6), (0.5, 1.0)])]));
                fig.text_member(Member { frame: Some(share_frame((0.5, 0.3), (4.0, 0.6))), ..words_member("Date") });
            }
            _ => {}
        }
    }
}

/// The bar of a timeline in each of its forms, in its own frame (x along it, y across its 9 mm), and its arrowheads by `User.Arrowhead` (0 none, 1 start, 2 end, 3 both).
fn bar(fig: &mut Figure, expanded: bool) {
    let pen = &mut fig.pen;
    let band = || shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]).open();
    pen.path(band().hidden_when(format!(
        "AND({},{},{})",
        unless("TimelineType", "Block"),
        unless("TimelineType", "Ruler"),
        unless("TimelineType", "Divided")
    )));
    pen.path(polyline(&[(0.0, 0.5), (1.0, 0.5)]).hidden_when(unless("TimelineType", "Line")));
    // Ticks of the ruler, every tenth of its length.
    let ticks: Vec<Path> =
        (1..10).map(|k| polyline(&[(f64::from(k) / 10.0, 0.0), (f64::from(k) / 10.0, 0.4)]).hidden_when(unless("TimelineType", "Ruler"))).collect();
    for tick in ticks {
        pen.path(tick);
    }
    pen.path(polyline(&[(0.0, 0.5), (1.0, 0.5)]).hidden_when(unless("TimelineType", "Divided")));
    // The cylinder: its two long sides and an end of half an ellipse at each end.
    let end = |x: f64| Path::from(w(x), h(0.0)).arc((w(x), h(1.0)), (f(format!("Width*{x}+Height*0.25")), h(0.5)), E::N(0.5)).open();
    pen.path(polyline(&[(0.0, 0.0), (1.0, 0.0)]).hidden_when(unless("TimelineType", "Cylindrical")));
    pen.path(polyline(&[(0.0, 1.0), (1.0, 1.0)]).hidden_when(unless("TimelineType", "Cylindrical")));
    pen.path(end(0.0).hidden_when(unless("TimelineType", "Cylindrical")));
    pen.path(end(1.0).hidden_when(unless("TimelineType", "Cylindrical")));
    if expanded {
        // The dotted lines up to the stretch of the timeline it zooms into, where its two handles are.
        let begin = (pen.hx(0), pen.hy(0));
        let finish = (pen.hx(1), pen.hy(1));
        pen.path(Path::from(w(0.0), h(1.0)).line(f(begin.0), f(begin.1)).open());
        pen.path(Path::from(w(1.0), h(1.0)).line(f(finish.0), f(finish.1)).open());
    }
    pen.set("BeginArrow", Cell::with_formula("IF(OR(User.Arrowhead=1,User.Arrowhead=3),4,0)", None));
    pen.set("EndArrow", Cell::with_formula("IF(OR(User.Arrowhead=2,User.Arrowhead=3),4,0)", None));
    fig.own_arrows = true;
}

/// The marker of a milestone in each of its forms, on the box (the place on the timeline), a leader up to its caption, and the caption where the text handle is (M8).
fn milestone(fig: &mut Figure) {
    let g = format!("Sheet.{MASTER_SHAPE_ID}");
    let marker = |path: Path, value: &str| path.hidden_when(unless_group("MilestoneType", value));
    let paths = vec![
        marker(shares(&[(0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.0, 0.5)]), "Diamond"),
        marker(shares(&[(0.0, 0.25), (1.0, 0.25), (1.0, 0.75), (0.0, 0.75)]), "Square"),
        marker(Path::ellipse((w(0.5), h(0.5)), w(0.5), h(0.17)), "Circle"),
        marker(shares(&[(0.0, 0.3), (1.0, 0.3), (0.5, 0.7)]), "Triangle"),
        marker(polyline(&[(0.0, 0.3), (1.0, 0.7)]), "X"),
        marker(polyline(&[(0.0, 0.7), (1.0, 0.3)]), "X"),
        marker(shares(&[(0.0, 0.6), (1.0, 0.6), (0.5, 0.9)]), "2 Triangle"),
        marker(shares(&[(0.0, 0.4), (1.0, 0.4), (0.5, 0.1)]), "2 Triangle"),
        marker(polyline(&[(0.5, 0.0), (0.5, 1.0)]), "Line"),
        marker(polyline(&[(0.5, 0.0), (0.5, 1.0)]), "Cylindrical Line"),
        marker(Path::ellipse((w(0.5), h(0.83)), w(0.5), h(0.17)), "Pin"),
        marker(polyline(&[(0.5, 0.0), (0.5, 0.66)]), "Pin"),
    ];
    fig.pen.member(Member::new("Marker", paths).cell("FillForegnd", Cell::with_formula(&format!("SHADE({g}!FillForegnd,30)"), None)));
    // The leader from the top of the marker up to the caption's handle.
    fig.pen.member(Member::new("Leader", vec![Path::from(w(0.5), h(1.0)).line(w(0.5), f(format!("{g}!Controls.Row_1.Y"))).open()]));
    caption(fig, 27.0);
}

/// The member that shows the caption (the date and the description), centred where the group's first handle is.
fn caption(fig: &mut Figure, width_mm: f64) {
    let g = format!("Sheet.{MASTER_SHAPE_ID}");
    let width = crate::stencil::family_general::figure::mm_member(width_mm);
    let high = crate::stencil::family_general::figure::mm_member(5.0);
    fig.text_member(Member { frame: Some([format!("{g}!Controls.Row_1"), format!("{g}!Controls.Row_1.Y"), width, high]), ..words_member("Caption") });
}

/// An interval in each of its forms: a block, a cylindrical block, a curly bracket and a square bracket over its stretch of the timeline, and its caption.
fn interval(fig: &mut Figure) {
    let form = |path: Path, value: &str| path.hidden_when(unless_group("IntervalType", value));
    let curly = polyline(&[(0.0, 0.2), (0.05, 0.6), (0.45, 0.6), (0.5, 1.0), (0.55, 0.6), (0.95, 0.6), (1.0, 0.2)]);
    let paths = vec![
        form(shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]), "Block"),
        form(shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]), "Cylindrical"),
        form(polyline(&[(0.0, 0.5), (1.0, 0.5)]), "Cylindrical"),
        form(curly, "Curly Bracket"),
        form(polyline(&[(0.0, 0.2), (0.0, 0.7), (1.0, 0.7), (1.0, 0.2)]), "Straight Bracket"),
        form(polyline(&[(0.0, 0.0), (1.0, 0.0)]), "Ruler"),
    ];
    let g = format!("Sheet.{MASTER_SHAPE_ID}");
    fig.pen.member(Member::new("Figure", paths).cell("FillForegnd", Cell::with_formula(&format!("TINT({g}!FillForegnd,40)"), None)));
    // The part done: a strip along the bottom, as long as the share `Prop.PercentComplete` says.
    let done = format!("MAX(0,MIN(100,{g}!Prop.PercentComplete))/100");
    let frame = [format!("{g}!Width*{done}*0.5"), format!("{g}!Height*0.15"), format!("{g}!Width*{done}"), format!("{g}!Height*0.3")];
    fig.pen.member(Member { frame: Some(frame), ..Member::new("Done", vec![shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)])]) });
    caption(fig, 40.0);
}

/// The today marker: a small flag on a leader, and the word Today (M4, M18).
fn today(fig: &mut Figure) {
    let g = format!("Sheet.{MASTER_SHAPE_ID}");
    fig.pen.member(
        Member::new("Marker", vec![shares(&[(0.2, 0.0), (0.8, 0.0), (0.5, 0.5)])])
            .cell("FillForegnd", Cell::with_formula(&format!("SHADE({g}!FillForegnd,30)"), None)),
    );
    fig.pen.member(Member::new("Leader", vec![Path::from(w(0.5), h(0.5)).line(w(0.5), f(format!("{g}!Controls.Row_1.Y"))).open()]));
    let mut words = Member {
        frame: Some([format!("{g}!Controls.Row_2"), format!("{g}!Controls.Row_2.Y"), format!("{g}!Width*1.33"), format!("{g}!Height*0.69")]),
        ..words_member("Caption")
    };
    words.text = Some("Today");
    fig.text_member(words);
}
