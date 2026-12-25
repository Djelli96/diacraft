//! The lines of a `shape=table` (S-R59 of): the line where its title bar meets the body, the
//! lines between its rows and between its columns. draw.io finds them from the sizes of the rows' cells and not from the box, so they are a section of the table's own.
//!
//! Each cell has a corner: its right side is the widths of its row's cells up to it, its bottom its own height below the bottom of the first cell of the row above. A row line
//! goes through the corners of its row and a column line through those of its column, one piece for each cell, so that the work and the rows grow with the cells.

use std::collections::HashMap;

use diacraft_doc::MAX_ROWS_PER_SECTION;

use super::{Path, Seg};
use crate::error::DrawioError;
use crate::model::contents::text::Header;
use crate::read::cells::{Cell, CellId, Graph, Role};
use crate::report::{Reading, Unit};
use crate::style::{Key, Style};

/// How near two places are one, in px.
const NEAR: f64 = 0.5;

/// A cell of a row: the size it counts with, and how many rows and columns it covers.
struct Held {
    w: f64,
    h: f64,
    span: (usize, usize),
}

/// A shown row: its height, how far its own title moves its cells to the right, where its line begins past the body's left side, and its cells in their order.
struct Row {
    height: f64,
    start: f64,
    line_from: f64,
    cells: Vec<Held>,
}

/// The rows of the section, made as the lines are found and no more than a section holds.
struct Drawn {
    size: P,
    segs: Vec<Seg>,
    /// The two ends of the last piece.
    last: Option<(P, P)>,
}

/// The lines of one column: its pieces, and where the line stands below the last row that had the column.
#[derive(Default)]
struct Column {
    pieces: Vec<(P, P)>,
    end: Option<(usize, P)>,
}

/// A place in px from the table's top left corner.
type P = (f64, f64);

impl Drawn {
    /// A straight piece from `from` to `to`. It goes on from the last piece where that one ends at `from`, and lengthens it where the two run the same way.
    fn piece(&mut self, from: P, to: P) {
        let (w, h) = self.size;
        let held = |p: P| (p.0.clamp(0.0, w), p.1.clamp(0.0, h));
        let (from, to) = (held(from), held(to));
        if same(from, to) || ![from.0, from.1, to.0, to.1].into_iter().all(f64::is_finite) {
            return;
        }
        let line = Seg::Line(to.0 / w, to.1 / h);
        match self.last {
            Some((start, end)) if same(end, from) && straight_on(start, end, to) => {
                if let Some(seg) = self.segs.last_mut() {
                    *seg = line;
                    self.last = Some((start, to));
                }
            }
            Some((_, end)) if same(end, from) && self.segs.len() < MAX_ROWS_PER_SECTION => {
                self.segs.push(line);
                self.last = Some((end, to));
            }
            _ if self.segs.len().saturating_add(2) <= MAX_ROWS_PER_SECTION => {
                self.segs.push(Seg::Move(from.0 / w, from.1 / h));
                self.segs.push(line);
                self.last = Some((from, to));
            }
            _ => {}
        }
    }
}

fn same(a: P, b: P) -> bool {
    (a.0 - b.0).abs() <= NEAR && (a.1 - b.1).abs() <= NEAR
}

/// Whether `c` is straight on from the piece from `a` to `b`.
fn straight_on(a: P, b: P, c: P) -> bool {
    let (ab, ac, bc) = ((b.0 - a.0, b.1 - a.1), (c.0 - a.0, c.1 - a.1), (c.0 - b.0, c.1 - b.1));
    (ab.0 * ac.1 - ab.1 * ac.0).abs() <= NEAR * ac.0.hypot(ac.1) && ab.0 * bc.0 + ab.1 * bc.1 >= 0.0
}

/// The lines of the table of cell `cid`, whose box is `size` px and whose title is in `header`, as a path with no fill in shares of the box; `None` when it draws none.
pub(in crate::model) fn lines(
    reading: &mut Reading<'_>,
    graph: &Graph,
    cid: CellId,
    style: &Style,
    header: Option<Header>,
    size: (f64, f64),
) -> Result<Option<Path>, DrawioError> {
    let (w, h) = size;
    if !(w > NEAR && h > NEAR) {
        return Ok(None);
    }
    let (body, title) = header.map_or(([0.0, 0.0, w, h], None), |header| header.past(size));
    let mut drawn = Drawn { size, segs: Vec::new(), last: None };
    if let Some((from, to)) = title.filter(|_| style.flag(Key::SwimlaneLine)) {
        drawn.piece(from, to);
    }
    let rows = rows_of(reading, graph, cid)?;
    let covered = covered(&rows);
    let merged = |a: (usize, usize), b: (usize, usize)| covered.get(&a).is_some_and(|owner| covered.get(&b) == Some(owner));
    let (across, down) = (style.flag(Key::RowLines), style.flag(Key::ColumnLines));
    let mut columns: Vec<Column> = Vec::new();
    let [left, mut top, ..] = body;
    for (r, row) in rows.iter().enumerate() {
        let below = top + row.cells.first().map_or(row.height, |cell| cell.h);
        let mut x = left + row.start;
        let mut at = (left + row.line_from, below);
        for (c, cell) in row.cells.iter().enumerate() {
            x += cell.w;
            let corner = (x, top + cell.h);
            let (next_row, next_column) = (r.saturating_add(1), c.saturating_add(1));
            if across && next_row < rows.len() && !merged((r, c), (next_row, c)) {
                drawn.piece(at, corner);
            }
            at = corner;
            if down && next_column < row.cells.len() {
                if columns.len() <= c {
                    columns.resize_with(next_column, Column::default);
                }
                if let Some(column) = columns.get_mut(c) {
                    let from = column.end.filter(|&(last, _)| last.saturating_add(1) == r).map_or((x, top), |(_, end)| end);
                    column.end = Some((r, corner));
                    if !merged((r, c), (r, next_column)) {
                        column.pieces.push((from, corner));
                    }
                }
            }
        }
        top = below;
    }
    for (from, to) in columns.into_iter().flat_map(|column| column.pieces) {
        drawn.piece(from, to);
    }
    Ok((!drawn.segs.is_empty()).then(|| Path::new(false, true, drawn.segs)))
}

/// For each place of a row and a column that a merged cell covers, which merged cell it is. No more places are looked at than twice the cells: merged cells that do not lie
/// over one another cover each place once.
fn covered(rows: &[Row]) -> HashMap<(usize, usize), usize> {
    let mut left = rows.iter().map(|row| row.cells.len()).sum::<usize>().saturating_mul(2);
    let mut places = HashMap::new();
    let mut owner = 0usize;
    for (r, row) in rows.iter().enumerate() {
        for (c, cell) in row.cells.iter().enumerate().filter(|(_, cell)| cell.span != (1, 1)) {
            owner = owner.saturating_add(1);
            for (down, under) in rows.iter().skip(r).take(cell.span.0).enumerate() {
                let along = under.cells.len().saturating_sub(c).min(cell.span.1);
                let Some(rest) = left.checked_sub(along.saturating_add(1)) else { return places };
                left = rest;
                for right in 0..along {
                    places.entry((r.saturating_add(down), c.saturating_add(right))).or_insert(owner);
                }
            }
        }
    }
    places
}

/// The shown rows of the table in their order, each with all its cells: a cell that a merged one hides keeps its place in the grid.
fn rows_of(reading: &mut Reading<'_>, graph: &Graph, cid: CellId) -> Result<Vec<Row>, DrawioError> {
    let shape = |id: CellId| graph.cell(id).filter(|cell| cell.role == Role::Shape);
    let mut rows = Vec::new();
    for child in graph.children(cid) {
        reading.charge(Unit::ModelCells, 1)?;
        let Some(row) = shape(*child).filter(|row| row.visible) else { continue };
        let mut cells = Vec::new();
        for held in graph.children(*child) {
            reading.charge(Unit::ModelCells, 1)?;
            let Some(cell) = shape(*held) else { continue };
            let alternate = cell.geometry.as_deref().and_then(|geometry| geometry.alternate_bounds);
            let (w, h) = alternate.or(cell.rect).map_or((0.0, 0.0), |rect| (rect.width, rect.height));
            let span = |name: &str| written(&cell.style, name).and_then(|value| value.parse::<usize>().ok()).map_or(1, |n| n.max(1));
            cells.push(Held { w, h, span: (span("rowspan"), span("colspan")) });
        }
        let start = start_of(row);
        let headless = written(&row.style, "swimlaneHead") == Some("0") || written(&row.style, "strokeColor") == Some("none");
        rows.push(Row { height: row.rect.map_or(0.0, |rect| rect.height), start, line_from: if headless { 0.0 } else { start }, cells });
    }
    Ok(rows)
}

/// The width of a row's own title, which its cells stand past.
fn start_of(row: &Cell) -> f64 {
    written(&row.style, "startSize").and_then(|value| value.parse::<f64>().ok()).filter(|size| size.is_finite() && *size > 0.0).unwrap_or(0.0)
}

/// The value a style's text gives `name`, the last one that it gives. Keys of rows and cells that only the table's lines ask for.
fn written<'a>(style: &'a str, name: &str) -> Option<&'a str> {
    style.rsplit(';').filter_map(|piece| piece.split_once('=')).find(|(key, _)| *key == name).map(|(_, value)| value)
}

/// What the reader keeps of a table beside its name for a save: its title bar (`title=1` when a line stands under it, else its `startSize`), which of its lines are off, and
/// `cells=own` when its lines rest on what a save of its rows and cells does not keep (a merged cell, a row with a title of its own). Empty when there is nothing to keep.
pub(in crate::model) fn kept(
    reading: &mut Reading<'_>,
    graph: &Graph,
    cid: CellId,
    style: &Style,
    header: Option<Header>,
    stroked: bool,
) -> Result<String, DrawioError> {
    let mut words = Vec::new();
    if header.is_some() {
        let under = stroked && style.flag(Key::SwimlaneLine);
        words.push(if under { "title=1".to_owned() } else { format!("startSize={}", style.num(Key::StartSize).unwrap_or(0.0)) });
    }
    for (key, word) in [(Key::SwimlaneLine, "swimlaneLine=0"), (Key::RowLines, "rowLines=0"), (Key::ColumnLines, "columnLines=0")] {
        if !style.flag(key) {
            words.push(word.to_owned());
        }
    }
    let rows = rows_of(reading, graph, cid)?;
    if rows.iter().any(|row| row.start > 0.0 || row.cells.iter().any(|cell| cell.span != (1, 1))) {
        words.push("cells=own".to_owned());
    }
    Ok(words.join(";"))
}
