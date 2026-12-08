//! **Icon Sets** (S-R7): one shape, several icons. Each set is one master whose shown icon follows its Display Icon row (Data Icon on Filled circles): 0 shows none, 1 to 5
//! the set's icons. Every icon is a group of paths hidden while the row holds another number (`NoShow`), drawn by DiaCraft (arrows, flags, lights, faces and marks are free figures);
//! the shape's fill colour follows the row too, in DiaCraft's status colours.
//!
//! * Our rule: Change Icon... opens the row in the Shape Data card (a program writes the row with `shapedata.set`); a data graphic that places a set writes the same row.
//! * Our rule: a traffic signal's icons are its lights: 1 green, 2 amber, 3 red, 4 none lit (the reference's default), 5 all three.

use super::build::{Figure, formula};
use super::looks;
use super::spec::Extra;
use crate::stencil::family_general::figure::{Facts, UserValue, f};
use crate::stencil::{MasterSpec, Units};

/// DiaCraft's status colours: green, amber, red, and a grey and a blue for the fourth and fifth icon of a set of five.
const COLOURS: [&str; 5] = ["RGB(0,153,68)", "RGB(242,169,0)", "RGB(204,32,39)", "RGB(128,128,128)", "RGB(0,102,204)"];

/// The number the row holds, as a formula: 0 to 5.
fn shown_number(row: &str) -> String {
    format!("LOOKUP(Prop.{row},\"0;1;2;3;4;5\")")
}

/// An arrow pointing at `degrees` (anticlockwise from the right) about the box's middle: a closed outline of seven points.
fn arrow(degrees: f64) -> String {
    let (s, c) = degrees.to_radians().sin_cos();
    let shape = [(0.45, 0.0), (0.0, 0.4), (0.0, 0.15), (-0.42, 0.15), (-0.42, -0.15), (0.0, -0.15), (0.0, -0.4)];
    let points: Vec<String> = shape
        .iter()
        .map(|(x, y)| {
            let (px, py) = (0.5 + x * c - y * s, 0.5 + x * s + y * c);
            format!("{:.4} {:.4}", px, py)
        })
        .collect();
    format!("G {}", points.join(" "))
}

/// The five icons of a set, in drawing words.
fn icons(short: &str) -> Vec<String> {
    let five = |list: [&str; 5]| list.iter().map(|s| (*s).to_owned()).collect::<Vec<String>>();
    match short {
        "trend-arrows-1" => [90.0, 45.0, 0.0, -45.0, -90.0].iter().map(|d| arrow(*d)).collect(),
        "trend-arrows-2" => [90.0, 45.0, 0.0, -45.0, -90.0].iter().map(|d| format!("~{}", arrow(*d))).collect(),
        "directions" => five([
            "G 0.5 0.92 0.92 0.12 0.08 0.12",
            "G 0.92 0.5 0.12 0.92 0.12 0.08",
            "G 0.12 0.88 0.88 0.88 0.5 0.08",
            "G 0.08 0.5 0.88 0.92 0.88 0.08",
            "G 0.5 0.92 0.92 0.5 0.5 0.08 0.08 0.5",
        ]),
        "flags" => (0..5).map(|_| "M 0.2 0 L 0.2 1; G 0.2 0.98 0.9 0.78 0.2 0.56".to_owned()).collect(),
        "status-icons" => five([
            "C 0.5 0.5 0.45; M 0.28 0.5 L 0.45 0.32 L 0.74 0.68",
            "G 0.5 0.95 0.95 0.08 0.05 0.08; M 0.5 0.7 L 0.5 0.4; M 0.5 0.26 L 0.5 0.2",
            "C 0.5 0.5 0.45; M 0.32 0.32 L 0.68 0.68; M 0.32 0.68 L 0.68 0.32",
            "C 0.5 0.5 0.45; M 0.36 0.62 A 0.64 0.62 0.5 0.78 L 0.5 0.4; M 0.5 0.28 L 0.5 0.22",
            "C 0.5 0.5 0.45; M 0.5 0.72 L 0.5 0.66; M 0.5 0.55 L 0.5 0.25",
        ]),
        "colored-shapes" => {
            five(["C 0.5 0.5 0.45", "G 0.5 0.95 0.95 0.08 0.05 0.08", "G 0.5 0.95 0.95 0.5 0.5 0.05 0.05 0.5", "R 0.1 0.1 0.9 0.9", "C 0.5 0.5 0.3"])
        }
        "lights" => (0..5).map(|_| "C 0.5 0.5 0.45; ~C 0.5 0.5 0.32".to_owned()).collect(),
        "traffic-signal-1" | "traffic-signal-2" | "traffic-signal-3" => signal(short),
        "ratings" => (1..=5)
            .map(|score| {
                let bars = ["0.02 0 0.2 0.25", "0.22 0 0.4 0.45", "0.42 0 0.6 0.65", "0.62 0 0.8 0.85", "0.82 0 1 1"];
                bars.iter().enumerate().map(|(i, b)| if i < score { format!("R {b}") } else { format!("~R {b}") }).collect::<Vec<_>>().join("; ")
            })
            .collect(),
        "faces" => five([
            "C 0.5 0.5 0.45; ~C 0.35 0.62 0.05; ~C 0.65 0.62 0.05; M 0.28 0.38 A 0.72 0.38 0.5 0.2",
            "C 0.5 0.5 0.45; ~C 0.35 0.62 0.05; ~C 0.65 0.62 0.05; M 0.32 0.34 A 0.68 0.34 0.5 0.26",
            "C 0.5 0.5 0.45; ~C 0.35 0.62 0.05; ~C 0.65 0.62 0.05; M 0.3 0.3 L 0.7 0.3",
            "C 0.5 0.5 0.45; ~C 0.35 0.62 0.05; ~C 0.65 0.62 0.05; M 0.32 0.26 A 0.68 0.26 0.5 0.34",
            "C 0.5 0.5 0.45; ~C 0.35 0.62 0.05; ~C 0.65 0.62 0.05; M 0.28 0.22 A 0.72 0.22 0.5 0.4",
        ]),
        "filled-circles" => five([
            "~C 0.5 0.5 0.45",
            "~C 0.5 0.5 0.45; S 0.5 0.5 0.5 0.95 0.95 0.5",
            "~C 0.5 0.5 0.45; S 0.5 0.95 0.95 0.5 0.5 0.05",
            "~C 0.5 0.5 0.45; S 0.5 0.5 0.5 0.95 0.95 0.5 0.5 0.05 0.05 0.5",
            "D 0.5 0.5 0.45",
        ]),
        "boxes" => (1..=5)
            .map(|level| {
                let boxes = ["0.02 0.3 0.24 0.7", "0.26 0.3 0.48 0.7", "0.52 0.3 0.74 0.7", "0.76 0.3 0.98 0.7"];
                boxes
                    .iter()
                    .enumerate()
                    .map(|(i, b)| if i < level.min(4) { format!("R {b}") } else { format!("~R {b}") })
                    .collect::<Vec<_>>()
                    .join("; ")
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// A traffic signal's five icons: its housing and three lights, the lit ones solid.
fn signal(short: &str) -> Vec<String> {
    let upright = short == "traffic-signal-1";
    let (housing, lights): (&str, [(f64, f64); 3]) =
        if upright { ("~R 0.1 0 0.9 1", [(0.5, 0.2), (0.5, 0.5), (0.5, 0.8)]) } else { ("~R 0 0.05 1 0.95", [(0.2, 0.5), (0.5, 0.5), (0.8, 0.5)]) };
    let r = if upright { 0.3 } else { 0.11 };
    let ring = |(x, y): (f64, f64)| format!("~C {x} {y} {r}");
    let lit = |(x, y): (f64, f64)| format!("C {x} {y} {r}");
    let words = |on: &[usize]| {
        let mut parts = vec![housing.to_owned()];
        for (i, at) in lights.iter().enumerate() {
            parts.push(if on.contains(&i) { lit(*at) } else { ring(*at) });
        }
        parts.join("; ")
    };
    vec![words(&[0]), words(&[1]), words(&[2]), words(&[]), words(&[0, 1, 2])]
}

/// Draws a master of the stencil.
pub(super) fn draw(spec: &MasterSpec, facts: &'static Facts, _extra: &'static Extra, _units: Units, fig: &mut Figure) {
    let short = spec.id.split('.').nth(1).unwrap_or("");
    let row = if short == "filled-circles" { "DataIcon" } else { "DisplayIcon" };
    let list = icons(short);
    if list.is_empty() {
        looks::plain(facts, fig);
        return;
    }
    // The number the row holds, in a `User` row of its own: a drawing word's condition holds no `;` (the words are apart at it).
    fig.pen.user("Icon", UserValue::Number(f(shown_number(row))));
    let n = "User.Icon".to_owned();
    let mut text = String::from("^R 0 0 1 1");
    for (i, icon) in list.iter().enumerate() {
        for part in icon.split(';') {
            text.push_str(&format!("; {{{n}<>{}}}{}", i + 1, part.trim()));
        }
    }
    looks::words(fig, &text);
    let colour = |i: usize| COLOURS.get(i).copied().unwrap_or("RGB(128,128,128)");
    let by_icon = format!("IF({n}=1,{},IF({n}=2,{},IF({n}=3,{},IF({n}=4,{},{}))))", colour(0), colour(1), colour(2), colour(3), colour(4));
    // Signals and ratings keep their own grey; the others take the colour of the icon shown.
    let fill = match short {
        "traffic-signal-1" | "traffic-signal-2" | "traffic-signal-3" => {
            format!("IF({n}=1,{},IF({n}=2,{},IF({n}=3,{},RGB(64,64,64))))", colour(0), colour(1), colour(2))
        }
        "ratings" | "boxes" | "filled-circles" => "RGB(0,102,204)".to_owned(),
        "trend-arrows-1" | "trend-arrows-2" => format!("IF({n}<=2,{},IF({n}=3,{},{}))", colour(0), colour(1), colour(2)),
        _ => by_icon,
    };
    fig.cell("FillForegnd", formula(&fill));
    fig.cell("FillPattern", super::build::number(1.0));
}
