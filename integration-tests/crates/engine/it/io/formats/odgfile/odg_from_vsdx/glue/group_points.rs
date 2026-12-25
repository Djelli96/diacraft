//! Connectors glued to the connection points of a group: LibreOffice puts four points of its own on a group, on the middles of the sides of the box of its members, so a group whose points lie
//! elsewhere says each of them in the file, and the connectors name those. The markup is read as LibreOffice reads it: each end of a connector stands where the point it names is.

use diacraft_doc::Document;
use diacraft_testkit::package::{MasterSpec, VsdxBuilder};
use serde_json::json;

use super::super::{Trip, cells, lines, page, rect, root_style};
use crate::run;
use crate::support::odg_build::{Dir, Drawing, content_of, open_drawing, part_of};

/// The rows of a group 4 by 2 that no program gives a group: a quarter of the top, a corner, the middle of the bottom, the middle of the right side, a place inside and one on the left.
const ROWS: [(&str, &str); 6] = [
    ("Width*0.25", "Height*1"),
    ("Width*0", "Height*0"),
    ("Width*0.5", "Height*0"),
    ("Width*1", "Height*0.5"),
    ("Width*0.25", "Height*0.75"),
    ("Width*0", "Height*0.25"),
];

/// The same places as shares of the group's frame, `x` from the left and `y` from the bottom.
const SHARES: [(f64, f64); 6] = [(0.25, 1.0), (0.0, 0.0), (0.5, 0.0), (1.0, 0.5), (0.25, 0.75), (0.0, 0.25)];

/// The four middles of the sides in the order DiaCraft's basic shapes have them: top, left, bottom, right.
const SIDES: [(&str, &str); 4] = [("Width*0.5", "Height*1"), ("Width*0", "Height*0.5"), ("Width*0.5", "Height*0"), ("Width*1", "Height*0.5")];

/// The number that a share of 4 (a `Width`) or of 2 (a `Height`) is.
fn value(formula: &str) -> f64 {
    let (side, share) = formula.split_once('*').expect("a share of a side");
    share.parse::<f64>().expect("a number") * if side == "Width" { 4.0 } else { 2.0 }
}

/// The section `Connection` of `rows`, each a formula of the width and one of the height.
fn points(rows: &[(&str, &str)]) -> String {
    let cell = |name: &str, formula: &str| format!(r#"<Cell N="{name}" V="{}" F="{formula}"/>"#, value(formula));
    let row = |(ix, (x, y)): (usize, &(&str, &str))| format!(r#"<Row T="Connection" IX="{ix}">{}{}</Row>"#, cell("X", x), cell("Y", y));
    format!(r#"<Section N="Connection">{}</Section>"#, rows.iter().enumerate().map(row).collect::<String>())
}

/// The cells of a group 4 by 2 whose pin is its middle, at (`x`, `y`), with the cells `more`.
fn frame(x: f64, y: f64, more: &[(&str, f64, &str)]) -> String {
    let place =
        [("PinX", x, ""), ("PinY", y, ""), ("Width", 4.0, ""), ("Height", 2.0, ""), ("LocPinX", 2.0, "Width*0.5"), ("LocPinY", 1.0, "Height*0.5")];
    cells(&[&place[..], more].concat())
}

/// Two boxes 2 by 1 in the lower left and the upper right corner of a group 4 by 2, as the shapes `id` and `id + 1`.
fn members(id: u32) -> String {
    [rect(id, 1.0, 0.5), rect(id + 1, 3.0, 1.5)].concat()
}

/// The group 5 with the cells `sheet` and the members 6 and 7.
fn group(sheet: &str) -> String {
    format!(r#"<Shape ID="5" Type="Group" LineStyle="0" FillStyle="0" TextStyle="0">{sheet}<Shapes>{}</Shapes></Shape>"#, members(6))
}

/// The line `id` from (`from`) to the box 1, and its rows: the begin glued to the row `row` of the group 5, the end to the whole of the box.
fn line(id: u32, row: u32, (x, y): (f64, f64)) -> (String, String) {
    let point = format!("PAR(PNT(Sheet.5!Connections.X{0},Sheet.5!Connections.Y{0}))", row + 1);
    let (w, h) = (4.25 - x, 2.0 - y);
    let sheet = cells(&[
        ("PinX", (x + 4.25) / 2.0, ""),
        ("PinY", (y + 2.0) / 2.0, ""),
        ("Width", w, ""),
        ("Height", h, ""),
        ("LocPinX", w / 2.0, ""),
        ("LocPinY", h / 2.0, ""),
        ("BeginX", x, &point),
        ("BeginY", y, &point),
        ("EndX", 4.25, ""),
        ("EndY", 2.0, ""),
        ("ObjType", 2.0, ""),
    ]) + &lines(&[(0.0, 0.0), (w, h)]);
    let glue = format!(
        r#"<Connect FromSheet="{id}" FromCell="BeginX" FromPart="9" ToSheet="5" ToCell="Connections.X{}" ToPart="{}"/><Connect FromSheet="{id}" FromCell="EndX" FromPart="12" ToSheet="1" ToCell="PinX" ToPart="3"/>"#,
        row + 1,
        row + 100
    );
    (format!(r#"<Shape ID="{id}" Type="Shape" LineStyle="0" FillStyle="0" TextStyle="0">{sheet}</Shape>"#), glue)
}

/// The drawing of the box 1, the group `group` (its points on the page at `places`) and a line to each row of `glued`, beside the master `master`.
fn drawing(group: &str, places: &[(f64, f64)], glued: &[u32], master: &str) -> Vec<u8> {
    let lines: Vec<(String, String)> = (20..).zip(glued).map(|(id, row)| line(id, *row, places[*row as usize])).collect();
    let shapes = [rect(1, 4.25, 2.0), group.to_owned(), lines.iter().map(|(shape, _)| shape.as_str()).collect()].concat();
    let rows: String = lines.iter().map(|(_, glue)| glue.as_str()).collect();
    let made = VsdxBuilder::new().styles(&root_style(""));
    let made = if master.is_empty() { made } else { made.master(MasterSpec::new(1, "Made").shapes(master)) };
    made.page(page("", &shapes).connects(&rows)).build()
}

/// Where the shares `SHARES` are on the page, for a group whose middle is at (4, 7), by `map` of a place about the middle.
fn places(map: impl Fn(f64, f64) -> (f64, f64)) -> Vec<(f64, f64)> {
    let on_page = |(x, y): &(f64, f64)| {
        let (dx, dy) = map((x - 0.5) * 4.0, (y - 0.5) * 2.0);
        (4.0 + dx, 7.0 + dy)
    };
    SHARES.iter().map(on_page).collect()
}

/// The value of the attribute `name` of the start tag `tag`.
fn attribute<'t>(tag: &'t str, name: &str) -> Option<&'t str> {
    let from = tag.find(&format!(" {name}=\""))? + name.len() + 3;
    tag[from..].split('"').next()
}

/// The start tags of the elements `name` of `content`, in order.
fn tags<'t>(content: &'t str, name: &str) -> Vec<&'t str> {
    content.match_indices(&format!("<{name} ")).map(|(at, _)| content[at..].split('>').next().unwrap_or_default()).collect()
}

/// The length `text` in inches.
fn inches(text: &str) -> f64 {
    let (number, unit) = text.split_at(text.find(|c: char| c.is_ascii_alphabetic()).expect("a unit"));
    let number: f64 = number.parse().expect("a number");
    match unit {
        "in" => number,
        "cm" => number / 2.54,
        "mm" => number / 25.4,
        _ => panic!("another unit: {text}"),
    }
}

/// Where LibreOffice puts the point `id` of the group whose members take up `(x0, y0, x1, y1)` on the page (inches, y down): one of its own four, or the element of the group with the number.
fn place_of(content: &str, id: u32, (x0, y0, x1, y1): (f64, f64, f64, f64)) -> Option<(f64, f64)> {
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    match id {
        0 => return Some((cx, y0)),
        1 => return Some((x1, cy)),
        2 => return Some((cx, y1)),
        3 => return Some((x0, cy)),
        _ => {}
    }
    let element = tags(content, "draw:glue-point").into_iter().find(|tag| attribute(tag, "draw:id") == Some(&id.to_string()))?;
    // Ten centimeters are the whole of a side, from the middle of the box.
    let share = |name: &str| inches(attribute(element, name).expect("a place")) * 2.54 / 10.0;
    Some((cx + share("svg:x") * (x1 - x0), cy + share("svg:y") * (y1 - y0)))
}

/// The file has each connector begin where the point it names is: the group's members take up `members` on the page (inches, y up, a page 11 high). Gives the ids the connectors name.
fn begins_at_its_points(what: &str, trip: &Trip, (x0, y0, x1, y1): (f64, f64, f64, f64)) -> Vec<u32> {
    let content = content_of(&trip.bytes());
    let members = (x0, 11.0 - y1, x1, 11.0 - y0);
    let connectors = tags(&content, "draw:connector");
    assert!(!connectors.is_empty(), "{what}: {content}");
    let begin = |tag: &&str| {
        let id: u32 = attribute(tag, "draw:start-glue-point").unwrap_or_else(|| panic!("{what}: no point: {tag}")).parse().expect("a number");
        let (x, y) = place_of(&content, id, members).unwrap_or_else(|| panic!("{what}: the group has no point {id}: {content}"));
        let (bx, by) = (inches(attribute(tag, "svg:x1").expect("a begin")), inches(attribute(tag, "svg:y1").expect("a begin")));
        assert!((x - bx).abs() < 1e-3 && (y - by).abs() < 1e-3, "{what}: point {id} at ({x}, {y}), the connector begins at ({bx}, {by}): {content}");
        id
    };
    connectors.iter().map(begin).collect()
}

/// The part each connector of the page is glued to the group 5 at.
fn parts(doc: &Document) -> Vec<Option<u32>> {
    doc.pages.get(0).unwrap().connects.iter().filter(|c| c.to_sheet == 5).map(|c| c.to_part).collect()
}

/// The elements of the points of the group stand before its members and after no other shape, as the content model of `draw:g` has them, and the entry of the group says whose they are.
fn says_its_points(what: &str, trip: &Trip, count: usize) {
    let content = content_of(&trip.bytes());
    let from = content.find("<draw:g ").unwrap_or_else(|| panic!("{what}: no group: {content}"));
    let first_member = from + 1 + content[from + 1..].find("<draw:custom-shape ").expect("a member");
    assert_eq!(content[from..first_member].matches("<draw:glue-point ").count(), count, "{what}: {content}");
    assert_eq!(content.matches("<draw:glue-point ").count(), count, "{what}: {content}");
    let entries = part_of(&trip.bytes(), "DiaCraft/document.xml");
    assert_eq!(entries.matches(r#" glue="own""#).count(), usize::from(count > 0), "{what}: {entries}");
    assert!(!entries.contains(" sides="), "{what}: {entries}");
}

/// **A connector glued to a point of a group begins at it in another program**: the group says its points, whatever the place of the group, and the drawing is whole.
#[test]
fn a_connector_glued_to_a_point_of_a_group_begins_at_that_point() {
    let quarter = std::f64::consts::FRAC_PI_2;
    let rows = points(&ROWS);
    let upright = places(|x, y| (x, y));
    let turned = places(|x, y| (-y, x));
    let mirrored = places(|x, y| (-x, y));
    let cases = [
        ("upright", group(&(frame(4.0, 7.0, &[]) + &rows)), upright.clone(), (2.0, 6.0, 6.0, 8.0), String::new()),
        ("turned", group(&(frame(4.0, 7.0, &[("Angle", quarter, "")]) + &rows)), turned, (3.0, 5.0, 5.0, 9.0), String::new()),
        ("mirrored", group(&(frame(4.0, 7.0, &[("FlipX", 1.0, "")]) + &rows)), mirrored, (2.0, 6.0, 6.0, 8.0), String::new()),
        (
            "the points of its master",
            [
                r#"<Shape ID="5" Type="Group" Master="1">"#,
                &cells(&[("PinX", 4.0, ""), ("PinY", 7.0, "")]),
                r#"<Shapes><Shape ID="6" Type="Shape" MasterShape="16"/><Shape ID="7" Type="Shape" MasterShape="17"/></Shapes></Shape>"#,
            ]
            .concat(),
            upright,
            (2.0, 6.0, 6.0, 8.0),
            group(&(frame(4.0, 7.0, &[]) + &rows)).replace(&members(6), &members(16)).replace(r#"ID="5""#, r#"ID="15""#),
        ),
    ];
    for (what, group, places, members, master) in cases {
        let trip = Trip::of(&drawing(&group, &places, &[4, 0, 3], &master));
        assert_eq!(begins_at_its_points(what, &trip, members), [8, 4, 7], "{what}");
        says_its_points(what, &trip, 6);
        assert_eq!(parts(&trip.after()), [Some(104), Some(100), Some(103)], "{what}: each end is on its row again");
        trip.same();
    }
}

/// **The box is that of the members**, and not the frame of the group: a group whose members take up its lower left quarter only.
#[test]
fn the_points_of_a_group_are_measured_in_the_box_of_its_members() {
    let sheet = frame(4.0, 7.0, &[]) + &points(&SIDES);
    let group = group(&sheet).replace(&rect(7, 3.0, 1.5), &rect(7, 1.0, 0.5));
    let sides = [(4.0, 8.0), (2.0, 7.0), (4.0, 6.0), (6.0, 7.0)];
    let trip = Trip::of(&drawing(&group, &sides, &[0, 1], ""));
    assert_eq!(begins_at_its_points("a frame larger than the members", &trip, (2.0, 6.0, 4.0, 7.0)), [4, 5]);
    says_its_points("a frame larger than the members", &trip, 4);
    trip.same();
}

/// **A group that LibreOffice has the points of already is written as it is**: the connectors name the standard points, and the group says none. So is one no connector is glued to at a point.
#[test]
fn a_group_whose_points_are_the_standard_ones_says_none() {
    let sides = [(4.0, 8.0), (2.0, 7.0), (4.0, 6.0), (6.0, 7.0)];
    let trip = Trip::of(&drawing(&group(&(frame(4.0, 7.0, &[]) + &points(&SIDES))), &sides, &[0, 1, 2, 3], ""));
    assert_eq!(begins_at_its_points("the four sides", &trip, (2.0, 6.0, 6.0, 8.0)), [0, 3, 2, 1]);
    says_its_points("the four sides", &trip, 0);
    trip.same();
    let trip = Trip::of(&drawing(&group(&(frame(4.0, 7.0, &[]) + &points(&ROWS))), &[], &[], ""));
    says_its_points("glued to at no point", &trip, 0);
    trip.same();
}

/// **A save into the file goes on naming the points the file has**: a connector added in DiaCraft names the element of its row, and one taken off leaves the group its points.
#[test]
fn a_connector_added_to_a_group_of_the_file_names_its_point() {
    let sheet = frame(4.0, 7.0, &[]) + &points(&ROWS);
    let trip = Trip::of(&drawing(&group(&sheet), &places(|x, y| (x, y)), &[4], ""));
    let mut s = trip.open();
    run(&mut s, "connector.add", json!({ "from": { "id": 5, "point": 5 }, "to": { "id": 1 } }));
    let said = run(&mut s, "file.save", json!({}));
    assert_eq!(said["checked"]["classes"], json!([]), "{said}");
    let mut named = begins_at_its_points("added", &trip, (2.0, 6.0, 6.0, 8.0));
    named.sort_unstable();
    assert_eq!(named, [8, 9]);
    says_its_points("added", &trip, 6);
    let mut found = parts(&trip.after());
    found.sort_unstable();
    assert_eq!(found, [Some(104), Some(105)]);
    // The first line goes, and the group keeps its points for the other.
    let mut s = trip.open();
    run(&mut s, "shape.delete", json!({ "ids": [20] }));
    let said = run(&mut s, "file.save", json!({}));
    assert_eq!(said["checked"]["classes"], json!([]), "{said}");
    assert_eq!(begins_at_its_points("taken off", &trip, (2.0, 6.0, 6.0, 8.0)), [9]);
    says_its_points("taken off", &trip, 6);
}

/// **The whole drawing written anew from the file** (another name) says the points once, not the file's and its own.
#[test]
fn a_file_saved_under_another_name_says_the_points_once() {
    let sheet = frame(4.0, 7.0, &[]) + &points(&ROWS);
    let trip = Trip::of(&drawing(&group(&sheet), &places(|x, y| (x, y)), &[4, 2], ""));
    let mut s = trip.open();
    run(&mut s, "file.save_as", json!({ "path": trip.beside("c.vsdx") }));
    run(&mut s, "file.save_as", json!({ "path": trip.beside("b.odg") }));
    assert_eq!(begins_at_its_points("again", &trip, (2.0, 6.0, 6.0, 8.0)), [8, 6]);
    says_its_points("again", &trip, 6);
    assert_eq!(parts(&trip.after()), [Some(104), Some(102)]);
}

/// **The points that another program gave a group stay the file's own**: the drawing written anew from such a file has each of its elements once, by its own number, and the connector names it.
#[test]
fn the_points_another_program_gave_a_group_are_not_said_twice() {
    let rect = |name: &str, (x, y): (u32, u32)| {
        format!(
            r#"<draw:rect draw:style-name="gr1" draw:layer="layout" draw:name="{name}" xml:id="{name}" draw:id="{name}" svg:width="2cm" svg:height="2cm" svg:x="{x}cm" svg:y="{y}cm"><text:p/></draw:rect>"#
        )
    };
    let group = format!(
        r#"<draw:g draw:name="g" xml:id="g" draw:id="g"><draw:glue-point draw:id="4" svg:x="2.5cm" svg:y="-5cm"/>{}{}</draw:g>"#,
        rect("m1", (3, 3)),
        rect("m2", (7, 3))
    );
    let line = r#"<draw:connector draw:style-name="gr1" draw:layer="layout" draw:type="line" draw:name="c" draw:start-shape="g" draw:start-glue-point="4" draw:end-shape="b" draw:end-glue-point="3" svg:x1="7.5cm" svg:y1="3cm" svg:x2="12cm" svg:y2="9cm" svg:d="M 7500 3000 L 12000 9000" svg:viewBox="0 0 4501 6001"><text:p/></draw:connector>"#;
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &Drawing::new().page(&format!("{group}{}{line}", rect("b", (12, 8)))));
    run(&mut s, "file.save_as", json!({ "path": dir.path("c.vsdx") }));
    run(&mut s, "file.save_as", json!({ "path": dir.path("d.odg") }));
    let content = content_of(&dir.read("d.odg"));
    let points = tags(&content, "draw:glue-point");
    assert_eq!(points.iter().map(|tag| attribute(tag, "draw:id")).collect::<Vec<_>>(), [Some("4")], "{content}");
    let begins: Vec<_> = tags(&content, "draw:connector").iter().map(|tag| attribute(tag, "draw:start-glue-point").map(str::to_owned)).collect();
    assert_eq!(begins, [Some("4".to_owned())], "{content}");
    let entries = part_of(&dir.read("d.odg"), "DiaCraft/document.xml");
    assert!(!entries.contains(r#" glue="own""#), "{entries}");
}
