//! A `table`'s outline, written back by its name with its title bar and the lines it hides. Its lines are not written: draw.io draws them from the rows.

use diacraft_doc::{Shape, SheetRef};
use diacraft_geom::kurbo::Size;
use diacraft_mxfile::write::number;

use super::super::PX;
use super::super::outline::{self, RowBudget, Section, Step};
use super::user_text;
use crate::draw::read::Reader;

/// The most `Geometry` rows read to see whether a table is written by its name, far past what the lines of one take.
const MOST_ROWS: usize = 4_096;

/// A straight line from one point to another, in drawing units.
type Leg = ((f64, f64), (f64, f64));

/// The keys of the `table` that the sections of a shape of that name draw: the box, and no other section but one with no fill that holds straight lines. `None` for any other outline,
/// and for a table whose lines rest on what a save does not keep, which is written as what it shows.
pub(super) fn keys(
    reader: &Reader<'_>,
    sheet: &SheetRef,
    (sections, walked, cut): (&[Section], &[Option<Vec<Step>>], bool),
    (size, rounding): (Size, f64),
) -> Option<Vec<(&'static str, String)>> {
    if cut || user_text(reader, sheet, "drawio_shape").as_deref() != Some("table") {
        return None;
    }
    let (body, lines) = match (sections, walked) {
        ([body], [Some(steps)]) => ((body, steps), None),
        ([body, lines], [Some(steps), Some(drawn)]) => ((body, steps), Some((lines, drawn))),
        _ => return None,
    };
    let body = outline::named(body.0, body.1, size, rounding)?;
    body.iter().find(|(key, _)| *key == "rounded")?;
    let kept = user_text(reader, sheet, "drawio_table").unwrap_or_default();
    let held = |word: &str| kept.split(';').any(|have| have == word);
    let lines = match lines {
        Some((lines, drawn)) if lines.no_fill => straight(drawn)?,
        Some(_) => return None,
        None => Vec::new(),
    };
    // draw.io draws the lines from the cells: where those would give other lines, the table is written as what it shows.
    if held("cells=own") {
        return None;
    }
    // The title bar is where its line is, or as the file had it when no line stands under it.
    let start = if held("title=1") {
        number(title(&lines, size)? * PX)
    } else {
        kept.split(';').find_map(|word| word.strip_prefix("startSize=")).unwrap_or("0").to_owned()
    };
    let mut keys = vec![("shape", "table".to_owned()), ("startSize", start)];
    keys.extend([("container", "1"), ("collapsible", "0"), ("childLayout", "tableLayout")].map(|(key, value)| (key, value.to_owned())));
    keys.extend(["swimlaneLine", "rowLines", "columnLines"].into_iter().filter(|key| held(&format!("{key}=0"))).map(|key| (key, "0".to_owned())));
    keys.extend(body.into_iter().filter(|(key, value)| !(*key == "rounded" && value == "0")));
    Some(keys)
}

/// Whether the shape was read from a `table` of a .drawio file.
pub(in super::super) fn is_table(shape: &Shape) -> bool {
    let rows = shape.sheet.sections.iter().filter(|section| section.name.as_str() == "User").flat_map(|section| &section.rows);
    let mut named = rows.filter(|row| row.name.as_deref() == Some("drawio_shape"));
    named.any(|row| row.cells.get("Value").and_then(|cell| cell.value.as_ref()).is_some_and(|value| value.text() == "table"))
}

/// Whether the shape is written as `shape=table` with a title bar, in which draw.io then has its title.
pub(in super::super) fn titled(reader: &Reader<'_>, sheet: &SheetRef, hidden: bool) -> bool {
    if user_text(reader, sheet, "drawio_shape").as_deref() != Some("table") {
        return false;
    }
    let (sections, cut) = outline::shown_for(reader, sheet, &RowBudget::new(MOST_ROWS), hidden);
    let size = Size::new(reader.number(sheet, "Width"), reader.number(sheet, "Height"));
    let walked = outline::walk_all(&sections, size);
    let written = keys(reader, sheet, (&sections, &walked, cut), (size, reader.number(sheet, "Rounding").max(0.0)));
    written.is_some_and(|keys| keys.iter().any(|(key, value)| *key == "startSize" && value != "0"))
}

/// The legs of a path of straight lines, each from where it begins to where it ends. A column of cells of other widths gives a line that slants.
fn straight(steps: &[Step]) -> Option<Vec<Leg>> {
    let mut legs = Vec::new();
    let mut at = None;
    for step in steps {
        match *step {
            Step::Move(to) => at = Some(to),
            Step::Line(to) => {
                let from = at.replace(to)?;
                legs.push(((from.x, from.y), (to.x, to.y)));
            }
            _ => return None,
        }
    }
    Some(legs)
}

/// How thick the title bar is, in drawing units: where the first line is, the one the reader writes for the title. A title at the top or the left only, the others from a flip.
fn title(lines: &[Leg], size: Size) -> Option<f64> {
    let &((x0, y0), (x1, y1)) = lines.first()?;
    let (start, depth) = if (y0 - y1).abs() <= (x0 - x1).abs() { (size.height - y0, size.height) } else { (x0, size.width) };
    (start > 0.0 && start < depth).then_some(start)
}
