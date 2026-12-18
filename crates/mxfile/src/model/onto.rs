//! A connector's end whose terminal is another connector (the edge terminal): **point glue to a connection point the
//! reader adds** on that connector.
//!
//! * **The place** is draw.io's, from the other connector's points as the reader placed them (its two ends and its waypoints, before a change routes anything): a **fixed** end
//!   (`exitX` and `exitY`, or `entryX` and `entryY`) at those shares of the box of the points plus its `Dx` and `Dy` px, with no flip and no outline, since a connector has none; a **floating**
//!   end half way along the path through them.
//! * **The row** is appended to the other connector's `Connection` section, which a connector has no other of. A fixed end's `X` is `Width*<a>` and its `Y` is `Height*0.5` plus `d`, `a` the
//!   share of the place along the line from the connector's begin to its end and `d` its distance to the left of that line, so a stretch or a turn keeps it. A floating end's row is the
//!   **middle of its own path** ([`MIDDLE_X`], [`MIDDLE_Y`]), so that it stays there when the connector is routed again. An end within half a px of a row of its own kind already
//!   added takes that row. A connector holds at most [`MOST_ROWS`] of them; an end past them is free.
//! * **The order** ([`Rounds`]): the connectors that end on no connector are made first. Then each round places every end whose terminal connector has both its ends placed; the rounds
//!   stop when one places none. A chain of connectors on one another is so placed from its far end. An end still waiting is on a loop of connectors, and is free. There are never more
//!   rounds than such ends.
//! * **Work.** Each end is charged to [`Unit::ModelItems`] before it is placed; a connector's points are measured once, when the first end is placed on it; the rows are found in a grid
//!   ([`points`](super::points)) and charged as it visits them. The rows are charged to the memory of the model before they are made.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Row, Section, Shape};

use super::ends::{End, Glue, Which};
use super::kit::{self, Forms, length, plain, round9};
use super::labels::Way;
use super::perimeter::Xf;
use super::points::{self, Base, Grid};
use super::{Builder, cost};
use crate::cells::{CellId, Graph, Link, Role};
use crate::error::DrawioError;
use crate::geom::{Pt, Rect, clamp_px};
use crate::report::{Reading, Unit};
use crate::style::{Key, Style};

/// The `X` and `Y` of a row at the middle of its own connector's path: an end that floats on it. A writer of draw.io files knows a floating end by exactly these.
pub const MIDDLE_X: &str = "PNTX(POINTALONGPATH(Geometry1.Path,0.5))";
/// The `Y` of the row of [`MIDDLE_X`].
pub const MIDDLE_Y: &str = "PNTY(POINTALONGPATH(Geometry1.Path,0.5))";

/// The most rows a connector is given for the ends on it.
pub(super) const MOST_ROWS: usize = 4_096;

/// The ends on connectors of one page that wait to be placed, and the connectors they are placed on. A connector is named here by its place in the walk's list.
#[derive(Default)]
pub(super) struct Rounds {
    /// How many ends of each connector that ends on one still wait.
    waiting: HashMap<usize, u8>,
    /// The ends on each connector that is named, in drawing order: the connector that has the end, and which end.
    ends: HashMap<usize, Vec<(usize, Which)>>,
    /// The connectors that are made and have ends to be placed on them.
    targets: HashMap<usize, Target>,
}

impl Rounds {
    /// The ends of the page's connectors (`connectors`, in drawing order) that name another of them. An end that names a connector that is not made (one below a connector) waits for
    /// nothing, and is free. Nothing is held for a page whose connectors end on no connector.
    pub(super) fn new(graph: &Graph, connectors: &[CellId]) -> Rounds {
        let named = |cid: CellId| {
            let links = graph.cell(cid).map_or([Link::None, Link::None], |c| [c.source, c.target]);
            links.map(|link| match link {
                Link::Cell(t) if graph.cell(t).is_some_and(|c| c.role == Role::Connector) => Some(t),
                _ => None,
            })
        };
        let mut out = Rounds::default();
        if !connectors.iter().any(|c| named(*c).iter().any(Option::is_some)) {
            return out;
        }
        let at: HashMap<usize, usize> = connectors.iter().enumerate().map(|(pos, c)| (c.index(), pos)).collect();
        for (pos, cid) in connectors.iter().enumerate() {
            for (which, target) in [Which::Source, Which::Target].into_iter().zip(named(*cid)) {
                let Some(target) = target.and_then(|t| at.get(&t.index()).copied()) else { continue };
                out.ends.entry(target).or_default().push((pos, which));
                let waiting = out.waiting.entry(pos).or_default();
                *waiting = waiting.saturating_add(1);
            }
        }
        out
    }

    /// Whether no connector of the page ends on another.
    pub(super) fn is_empty(&self) -> bool {
        self.waiting.is_empty() && self.ends.is_empty() && self.targets.is_empty()
    }

    /// Whether the connector `pos` has an end that waits.
    pub(super) fn waits(&self, pos: usize) -> bool {
        self.waiting.contains_key(&pos)
    }

    /// Whether ends wait to be placed on the connector `pos`.
    pub(super) fn wanted(&self, pos: usize) -> bool {
        self.ends.contains_key(&pos)
    }

    /// The ends of the next round: those on the connectors `made`, in the order of the connectors that have them, the begin before the end, with the connector each is on.
    pub(super) fn round(&mut self, made: &[usize]) -> Vec<(usize, Which, usize)> {
        let mut out = Vec::new();
        for on in made {
            out.extend(self.ends.remove(on).unwrap_or_default().into_iter().map(|(pos, which)| (pos, which, *on)));
        }
        out.sort_unstable_by_key(|(pos, which, _)| (*pos, which.index()));
        out
    }

    /// Counts one end of the connector `pos` as placed: whether it was the last that waited.
    pub(super) fn placed(&mut self, pos: usize) -> bool {
        let Some(waiting) = self.waiting.get_mut(&pos) else { return false };
        *waiting = waiting.saturating_sub(1);
        let last = *waiting == 0;
        if last {
            self.waiting.remove(&pos);
        }
        last
    }

    /// The connectors that still wait, in drawing order: those on a loop of connectors, and those that wait for one of them.
    pub(super) fn left(&mut self) -> Vec<usize> {
        let mut out: Vec<usize> = self.waiting.drain().map(|(pos, _)| pos).collect();
        out.sort_unstable();
        out
    }

    pub(super) fn add_target(&mut self, pos: usize, target: Target) {
        self.targets.insert(pos, target);
    }

    pub(super) fn target(&mut self, pos: usize) -> Option<&mut Target> {
        self.targets.get_mut(&pos)
    }

    /// The connectors ends were placed on, in drawing order.
    pub(super) fn take_targets(&mut self) -> Vec<(usize, Target)> {
        let mut out: Vec<(usize, Target)> = self.targets.drain().collect();
        out.sort_unstable_by_key(|(pos, _)| *pos);
        out
    }
}

/// What one added row holds, in the connector's own frame, in inches.
#[derive(Clone, Copy, Debug)]
enum Place {
    /// A share `a` of the way along the line from the begin to the end, and `d` to its left: an end fixed at a place.
    Along { a: f64, d: f64 },
    /// The middle of the connector's path: an end that floats.
    Middle,
}

/// A row added to a connector: what it is, and where it is in the connector's frame.
#[derive(Clone, Copy, Debug)]
struct Added {
    place: Place,
    local: (f64, f64),
}

/// A connector that ends are placed on: what is measured of it, and the rows it was given.
pub(super) struct Target {
    id: u32,
    /// The box of its points on the page, px.
    bounds: Rect,
    /// Half way along the path through its points.
    middle: Pt,
    /// Its own frame, and how a place of the page is brought into it.
    axes: Axes,
    grid: Grid,
    rows: Vec<Added>,
    /// The row of a floating end, once one is added: the middle of the path, which no fixed end takes.
    middle_row: Option<u32>,
}

/// Where a connector's own frame lies: its line in the frame its cells are measured in ([`Line`](super::edges::Line) and [`Space`](super::edges::Space)).
pub(super) struct Axes {
    pub(super) space: super::edges::Space,
    pub(super) line: super::edges::Line,
}

impl Axes {
    /// A place of the page (px) in the connector's frame (inches).
    fn local(&self, p: Pt) -> (f64, f64) {
        self.line.to_frame(self.space.map(p))
    }
}

impl Target {
    /// The connector `id` whose points on the page are `points` (its begin, its waypoints and its end), with the frame `axes`.
    pub(super) fn new(reading: &mut Reading<'_>, id: u32, points: &[Pt], axes: Axes) -> Result<Target, DrawioError> {
        reading.charge(Unit::ModelItems, 3u64.saturating_mul(u64::try_from(points.len()).unwrap_or(u64::MAX)))?;
        let first = points.first().copied().unwrap_or_default();
        let (mut low, mut high) = (first, first);
        for p in points {
            low = Pt { x: low.x.min(p.x), y: low.y.min(p.y) };
            high = Pt { x: high.x.max(p.x), y: high.y.max(p.y) };
        }
        let bounds = Rect { x: low.x, y: low.y, width: high.x - low.x, height: high.y - low.y };
        let middle = Way::new(points).place(0.0, 0.0, Pt::default(), false);
        let xf = Xf { centre: bounds.centre(), w: 0.0, h: 0.0, rotation: 0.0, flip: (false, false) };
        Ok(Target { id, bounds, middle, axes, grid: Grid::new(&Base::None, &xf), rows: Vec::new(), middle_row: None })
    }

    /// The end `which` of a connector of `style` on this one: fixed at its `exitX` and `exitY` (or `entryX` and `entryY`) shares of the box of the points, else floating at the middle.
    /// Glued by point glue to a row of this connector, an old one of its own kind within half a px of the place or a new one. `None` for a connector that has all the rows it takes.
    pub(super) fn place(&mut self, reading: &mut Reading<'_>, style: &Style, which: Which) -> Result<Option<End>, DrawioError> {
        reading.charge(Unit::ModelItems, 8)?;
        let (keys, offsets) = match which {
            Which::Source => ((Key::ExitX, Key::ExitY), (Key::ExitDx, Key::ExitDy)),
            Which::Target => ((Key::EntryX, Key::EntryY), (Key::EntryDx, Key::EntryDy)),
        };
        let (at, place) = match (style.num(keys.0), style.num(keys.1)) {
            (Some(x), Some(y)) => {
                let (dx, dy) = (style.num(offsets.0).unwrap_or(0.0), style.num(offsets.1).unwrap_or(0.0));
                let at = Pt { x: clamp_px(self.bounds.x + x * self.bounds.width + dx), y: clamp_px(self.bounds.y + y * self.bounds.height + dy) };
                let local = self.axes.local(at);
                let width = self.axes.line.width();
                let a = if width > 0.0 { local.0 / width } else { 0.0 };
                (at, Place::Along { a: round9(a), d: round9(local.1) })
            }
            _ => (self.middle, Place::Middle),
        };
        let end = |at, ix| Some(End { at, glue: Glue::Point(self.id, ix), axis: None, placed: true });
        match place {
            Place::Middle => {
                if let Some(ix) = self.middle_row {
                    return Ok(end(self.middle, ix));
                }
            }
            Place::Along { .. } => {
                if let Some((ix, row_at)) = self.grid.find(at, reading)? {
                    return Ok(end(row_at, ix));
                }
            }
        }
        if self.rows.len() >= MOST_ROWS {
            return Ok(None);
        }
        let ix = u32::try_from(self.rows.len()).unwrap_or(u32::MAX);
        match place {
            Place::Middle => self.middle_row = Some(ix),
            Place::Along { .. } => {
                // The grid numbers its rows from its own count, so count the rows kept out of it first.
                self.grid.base = self.rows.len().saturating_sub(self.grid.added.len());
                self.grid.add(Pt::default(), at);
            }
        }
        let local = self.axes.local(at);
        self.rows.push(Added { place, local });
        Ok(end(at, ix))
    }

    /// The rows as the connector's `Connection` section: `None` when no end was placed.
    fn section(&self, forms: &mut Forms<'_>) -> Result<Option<Section>, DrawioError> {
        if self.rows.is_empty() {
            return Ok(None);
        }
        let width = self.axes.line.width();
        let mut section = Section::new("Connection", None);
        let mut rows: Vec<Arc<Row>> = Vec::with_capacity(self.rows.len());
        for (ix, row) in self.rows.iter().enumerate() {
            let (x, y) = match row.place {
                Place::Along { a, d } => {
                    let x = if width > 0.0 { points::shifted(forms, "Width", a, width, 0.0)? } else { length(round9(row.local.0)) };
                    (x, points::shifted(forms, "Height", 0.5, 0.0, d)?)
                }
                Place::Middle => (forms.length(MIDDLE_X, row.local.0)?, forms.length(MIDDLE_Y, row.local.1)?),
            };
            let ix = u32::try_from(ix).unwrap_or(u32::MAX);
            rows.push(kit::row(ix, None, vec![("X", x), ("Y", y), ("DirX", plain(0.0)), ("DirY", plain(0.0)), ("Type", plain(0.0))]));
        }
        section.rows = rows.into();
        Ok(Some(section))
    }
}

impl Builder {
    /// Gives the made connector `shape` the rows the ends on it added, charged to the work and the memory of the model as every section is (its place in the sheet's list was paid with
    /// the sheet).
    pub(super) fn add_rows(&mut self, reading: &mut Reading<'_>, target: &Target, shape: &mut Arc<Shape>) -> Result<(), DrawioError> {
        let Some(section) = target.section(&mut self.forms())? else { return Ok(()) };
        let (mut bytes, mut items) = (cost::section(section.rows.capacity()), 1usize);
        for row in &section.rows {
            let (b, n) = cost::row(row);
            bytes = bytes.saturating_add(b);
            items = items.saturating_add(n);
        }
        reading.charge(Unit::ModelItems, u64::try_from(items).unwrap_or(u64::MAX))?;
        self.tally.charge(bytes)?;
        match self.let_go.as_mut() {
            // A read that only counts keeps no sheet whole: the rows are let go, as the sections of the shape were.
            Some(gone) => *gone = gone.saturating_add(u64::try_from(bytes).unwrap_or(u64::MAX)),
            None => Arc::make_mut(&mut Arc::make_mut(shape).sheet).sections.push(Arc::new(section)),
        }
        Ok(())
    }
}
