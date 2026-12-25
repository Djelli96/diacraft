//! Which cells of a sheet are lengths, and the list of units a save writes for those the markup gives another unit
//! (and "Which tokens a save writes").

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Cell, Section, Sheet};

use super::{Of, Place, Unit, Units};

/// The longest word of a unit that a list may spell. One word can stand for every length of a drawing, and a save repeats it for each.
const MOST_UNIT_BYTES: usize = 32;

/// The frame cells of a shape's own sheet, for which one token can stand with the cells of its outline rows.
const FRAME: [&str; 16] = [
    "PinX",
    "PinY",
    "Width",
    "Height",
    "LocPinX",
    "LocPinY",
    "BeginX",
    "BeginY",
    "EndX",
    "EndY",
    "TxtPinX",
    "TxtPinY",
    "TxtWidth",
    "TxtHeight",
    "TxtLocPinX",
    "TxtLocPinY",
];

/// The other cells of a shape's or a style sheet's own sheet that are lengths.
const STYLE: [&str; 9] =
    ["LineWeight", "LeftMargin", "RightMargin", "TopMargin", "BottomMargin", "ShapeShdwOffsetX", "ShapeShdwOffsetY", "Rounding", "DefaultTabStop"];

/// The cells of a page that are lengths.
const PAGE: [&str; 8] =
    ["PageWidth", "PageHeight", "PageScale", "DrawingScale", "PageLeftMargin", "PageRightMargin", "PageTopMargin", "PageBottomMargin"];

/// A length cell of the model that the markup is compared with.
struct Found {
    place: Place,
    unit: Unit,
    /// The markup gives the cell another unit.
    differs: bool,
    /// A token of a unit alone can stand for it.
    alone: bool,
}

/// The list for the sheet `model`. `own` and `row` say the unit the reader gives a cell of the sheet, and a cell of the row at an index of a section,
/// from the markup alone, or `None` for a cell that is not compared (the reader gives none, or the data carries its section whole). A unit that a
/// token cannot spell is left out.
pub(crate) fn list(model: &Sheet, of: Of, own: impl Fn(&str) -> Option<Unit>, row: impl Fn(&Section, usize, &str) -> Option<Unit>) -> Units {
    let mut found = Vec::new();
    let mut names: Vec<(&str, &Cell)> = model.cells.iter().map(|(name, cell)| (name.as_str(), cell)).collect();
    names.sort_unstable_by_key(|(name, _)| *name);
    for (name, cell) in names {
        if !own_length(of, name) || !writable(&cell.unit) {
            continue;
        }
        let Some(markup) = own(name) else { continue };
        let differs = !same(&cell.unit, &markup);
        found.push(Found { place: Place::Cell(name.to_owned()), unit: cell.unit.clone(), differs, alone: stands_alone(of, name) });
    }
    for section in &model.sections {
        rows_of(section, of, &row, &mut found);
    }
    compacted(found)
}

/// Whether a token of a unit alone stands for the cell `name` of a sheet of `of`.
pub(crate) fn stands_alone(of: Of, name: &str) -> bool {
    match of {
        Of::Shape => FRAME.contains(&name),
        Of::Page => PAGE.contains(&name),
        Of::Style => false,
    }
}

/// Whether `name` is a length cell of the own sheet of `of`.
pub(crate) fn own_length(of: Of, name: &str) -> bool {
    match of {
        Of::Shape => FRAME.contains(&name) || STYLE.contains(&name),
        Of::Page => PAGE.contains(&name),
        Of::Style => STYLE.contains(&name),
    }
}

/// Whether the rows of the section `name` are a shape's outline, whose cells a token of a unit alone stands for.
pub(crate) fn is_outline(name: &str) -> bool {
    matches!(name, "Geometry" | "Connection" | "Controls")
}

/// Whether the cell `name` of a row of `section`, of the row type `row_type`, is a length.
pub(crate) fn row_length(section: &str, row_type: Option<&str>, name: &str, cell: &Cell) -> bool {
    match section {
        // The cells of a relative row are shares of the frame.
        "Geometry" if row_type.is_some_and(|kind| kind.starts_with("Rel")) => false,
        "Geometry" => match name {
            "X" | "Y" => true,
            "A" => matches!(row_type, Some("ArcTo" | "EllipticalArcTo" | "Ellipse" | "InfiniteLine")),
            "B" => matches!(row_type, Some("EllipticalArcTo" | "Ellipse" | "InfiniteLine")),
            "C" | "D" => row_type == Some("Ellipse"),
            _ => false,
        },
        "Connection" => matches!(name, "X" | "Y"),
        "Controls" => matches!(name, "X" | "Y" | "XDyn" | "YDyn"),
        "Character" => matches!(name, "Size" | "Letterspace"),
        // A negative line spacing is a share of the font's size.
        "Paragraph" if name == "SpLine" => cell.value.as_ref().and_then(diacraft_doc::Value::number).is_none_or(|v| v >= 0.0),
        "Paragraph" => matches!(name, "IndFirst" | "IndLeft" | "IndRight" | "SpBefore" | "SpAfter" | "BulletFontSize"),
        "Tabs" => name.starts_with("Position"),
        _ => false,
    }
}

/// Whether two units are one, case set aside.
pub(crate) fn same(a: &Unit, b: &Unit) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => a.eq_ignore_ascii_case(b),
        _ => false,
    }
}

/// Whether `text` is a word a token can spell a unit with: ASCII letters, digits and `_`.
pub(crate) fn is_word(text: &str) -> bool {
    !text.is_empty() && text.len() <= MOST_UNIT_BYTES && text.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

fn writable(unit: &Unit) -> bool {
    unit.as_deref().is_none_or(is_word)
}

/// The length cells of the rows of `section`, each by row and by name. A cell that has one unit in every row that holds it is named for every row.
fn rows_of(section: &Section, of: Of, row: &impl Fn(&Section, usize, &str) -> Option<Unit>, found: &mut Vec<Found>) {
    let name = section.name.as_str();
    let mut uniform: HashMap<&str, Option<&Unit>> = HashMap::new();
    for held in section.rows.iter() {
        for (cell_name, cell) in &held.cells {
            let one = uniform.entry(cell_name.as_str()).or_insert(Some(&cell.unit));
            if one.is_some_and(|unit| !same(unit, &cell.unit)) {
                *one = None;
            }
        }
    }
    let alone = of == Of::Shape && is_outline(name);
    for (at, held) in section.rows.iter().enumerate() {
        let mut cells: Vec<(&str, &Cell)> = held.cells.iter().map(|(n, c)| (n.as_str(), c)).collect();
        cells.sort_unstable_by_key(|(n, _)| *n);
        for (cell_name, cell) in cells {
            if !row_length(name, held.row_type.as_deref(), cell_name, cell) || !writable(&cell.unit) {
                continue;
            }
            let Some(markup) = row(section, at, cell_name) else { continue };
            let every = uniform.get(cell_name).is_some_and(Option::is_some);
            let number = if every { None } else { u32::try_from(at).ok().map(|at| at.saturating_add(1)) };
            let place = Place::Row { section: name.to_owned(), ix: section.ix, row: number, cell: cell_name.to_owned() };
            found.push(Found { place, unit: cell.unit.clone(), differs: !same(&cell.unit, &markup), alone });
        }
    }
}

/// The tokens for `found`: the unit that most of the differing frame and outline cells have stands alone where no such cell that does not differ
/// has another, and each other differing cell has a token of its own.
fn compacted(found: Vec<Found>) -> Units {
    // For each unit: how many differing frame and outline cells have it, and the first of them.
    let mut counts: HashMap<Option<String>, (usize, usize)> = HashMap::new();
    for (at, cell) in found.iter().enumerate().filter(|(_, cell)| cell.alone && cell.differs) {
        let count = counts.entry(cell.unit.as_deref().map(str::to_ascii_uppercase)).or_insert((0, at));
        count.0 = count.0.saturating_add(1);
    }
    let most = counts.values().max_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1))).and_then(|&(_, first)| found.get(first));
    let alone = most.map(|cell| cell.unit.clone()).filter(|unit| found.iter().filter(|c| c.alone && !c.differs).all(|c| same(&c.unit, unit)));
    let mut said: HashSet<Place> = HashSet::new();
    let mut cells = Vec::new();
    for cell in found {
        let covered = cell.alone && alone.as_ref().is_some_and(|unit| same(unit, &cell.unit));
        if cell.differs && !covered && said.insert(cell.place.clone()) {
            cells.push((cell.place, cell.unit));
        }
    }
    Units { alone, cells }
}
