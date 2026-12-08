//! What a part of a panel is, read from its cells, and the grid of an enclosure's spaces.
//!
//! **The grid** is DiaCraft's own residential equipment (the sample the release carries): an enclosure is [`WIDTH`] wide and [`FIXED_HEIGHT`] plus a [`ROW_PITCH`] for each row of two
//! spaces high; odd spaces stand in the left column and even ones in the right, numbered from the top; the middle of a space is at [`COLUMNS`] from the left edge and at
//! [`FIRST_ROW`] plus a row pitch for each row above it below the top edge. Every measure is a share of the enclosure's own box, so that a page of another scale changes nothing:
//! `sx` is the box's width over [`WIDTH`] and `sy` its height over the height of the enclosure the stencil draws.
//!
//! **Hostile input.** A file can hold any text in any cell. A number that is not finite or is past [`MAX_COORD`] makes the shape none of ours, a name is cut to [`MAX_NAME_CHARS`]
//! characters with every control character a space, and a `User.Spaces` other than 8, 12 or 24 makes the shape no enclosure.

use diacraft_doc::{CellAddr, Document, RowKey, SectionKey, Shape, ShapeRef, SheetRef};

use crate::draw::MAX_COORD;
use crate::draw::read::Reader;
use crate::draw::route::P;

/// The width of the enclosure the stencil draws, in inches.
pub const WIDTH: f64 = 3.4;
/// The height of an enclosure that is not its rows: what is above the first row of spaces and below the last.
pub const FIXED_HEIGHT: f64 = 1.2;
/// The height of one row of two spaces.
pub const ROW_PITCH: f64 = 0.52;
/// The middle of the left and of the right column, from the left edge.
pub const COLUMNS: [f64; 2] = [1.06, 2.34];
/// The middle of the first row, below the top edge.
pub const FIRST_ROW: f64 = 1.06;

/// The most characters of a circuit's or a load's name that is shown or compared.
pub(super) const MAX_NAME_CHARS: usize = 120;
/// What two places, or a pin and the middle of a space, are the same within: inches.
pub(super) const SAME: f64 = 1.0e-7;
/// What a distance or a reach is allowed beyond its figure, for the last digits of a sum.
const SLACK: f64 = 1.0e-6;

/// The word a part's `User.DiaCraftPart` row holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Word {
    Enclosure,
    Breaker1,
    Breaker2,
    Filler,
    Symbol1,
    Symbol2,
    Load,
    Directory,
}

impl Word {
    /// The part the marker's text names; `None` for any other text (a plant, a bed, a word of another program).
    fn parse(text: &str) -> Option<Word> {
        Some(match text {
            "enclosure-8" | "enclosure-12" | "enclosure-24" => Word::Enclosure,
            "breaker-1" => Word::Breaker1,
            "breaker-2" => Word::Breaker2,
            "filler" => Word::Filler,
            "symbol-1" => Word::Symbol1,
            "symbol-2" => Word::Symbol2,
            "load" => Word::Load,
            "directory" => Word::Directory,
            _ => return None,
        })
    }

    /// The word as the marker spells it, as `panel.inspect` names a part's kind.
    pub(super) fn word(self) -> &'static str {
        match self {
            Word::Enclosure => "enclosure",
            Word::Breaker1 => "breaker-1",
            Word::Breaker2 => "breaker-2",
            Word::Filler => "filler",
            Word::Symbol1 => "symbol-1",
            Word::Symbol2 => "symbol-2",
            Word::Load => "load",
            Word::Directory => "directory",
        }
    }

    pub(super) fn is_breaker(self) -> bool {
        matches!(self, Word::Breaker1 | Word::Breaker2)
    }

    /// Whether the part takes a space of an enclosure.
    pub(super) fn takes_a_space(self) -> bool {
        matches!(self, Word::Breaker1 | Word::Breaker2 | Word::Filler)
    }

    pub(super) fn is_symbol(self) -> bool {
        matches!(self, Word::Symbol1 | Word::Symbol2)
    }

    /// Whether the part takes two spaces of a column.
    pub(super) fn is_double(self) -> bool {
        self == Word::Breaker2
    }
}

/// The spaces a part is in or is aimed at: one, or for a double-pole breaker one and the next of its column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Place {
    /// The lower space number.
    pub first: u32,
    pub double: bool,
}

impl Place {
    /// The space numbers, the lower first.
    pub(super) fn spaces(self) -> impl Iterator<Item = u32> {
        [Some(self.first), self.double.then(|| self.first.saturating_add(2))].into_iter().flatten()
    }
}

/// An enclosure's spaces, where they are on the page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Grid {
    /// The enclosure's shape `ID`.
    pub id: u32,
    /// The lower left corner of its box, on the page.
    pub left: f64,
    pub bottom: f64,
    pub width: f64,
    pub height: f64,
    /// 8, 12 or 24.
    pub spaces: u32,
}

impl Grid {
    fn rows(&self) -> u32 {
        self.spaces / 2
    }

    fn scales(&self) -> (f64, f64) {
        (self.width / WIDTH, self.height / (FIXED_HEIGHT + ROW_PITCH * f64::from(self.rows())))
    }

    /// The middle of space `space` (from 1) on the page.
    pub(super) fn middle(&self, space: u32) -> P {
        let (sx, sy) = self.scales();
        let at = space.saturating_sub(1);
        let column = COLUMNS[usize::from(at % 2 == 1)];
        let down = FIRST_ROW + ROW_PITCH * f64::from(at / 2);
        (self.left + column * sx, self.bottom + self.height - down * sy)
    }

    /// The middle of a place: of its space, or between the two.
    pub(super) fn centre(&self, place: Place) -> P {
        let first = self.middle(place.first);
        if !place.double {
            return first;
        }
        let second = self.middle(place.first.saturating_add(2));
        (first.0, (first.1 + second.1) / 2.0)
    }

    /// Every place of one kind, by their lower numbers.
    pub(super) fn places(&self, double: bool) -> impl Iterator<Item = Place> + '_ {
        let last = if double { self.spaces.saturating_sub(2) } else { self.spaces };
        (1..=last).map(move |first| Place { first, double })
    }

    /// The space whose middle is nearest `pin` among those within half a pitch of it in both directions, with the distance.
    fn near_space(&self, pin: P) -> Option<(u32, f64)> {
        let (sx, sy) = self.scales();
        let reach = ((COLUMNS[1] - COLUMNS[0]) / 2.0 * sx + SLACK, ROW_PITCH / 2.0 * sy + SLACK);
        let mut best: Option<(u32, f64)> = None;
        for space in 1..=self.spaces {
            let middle = self.middle(space);
            let (dx, dy) = ((pin.0 - middle.0).abs(), (pin.1 - middle.1).abs());
            if dx <= reach.0 && dy <= reach.1 {
                let distance = dx.hypot(dy);
                if best.is_none_or(|(_, d)| distance < d - SLACK) {
                    best = Some((space, distance));
                }
            }
        }
        best
    }
}

/// The distance between two points.
pub(super) fn distance(a: P, b: P) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// Whether two points are the same place.
pub(super) fn same_point(a: P, b: P) -> bool {
    (a.0 - b.0).abs() <= SAME && (a.1 - b.1).abs() <= SAME
}

/// Which enclosure of a page, and which place of it, a part pinned at `pin` is aimed at: the one whose space's middle is nearest the pin within half a pitch; a double-pole
/// breaker takes the two spaces of that column whose common middle is nearest. `None` for a pin within half a pitch of no space. Of two as near, the first enclosure in the page's order
/// and the lower number.
pub(super) fn aim(grids: &[Grid], pin: P, double: bool) -> Option<(usize, Place)> {
    let mut best: Option<(usize, u32, f64)> = None;
    for (index, grid) in grids.iter().enumerate() {
        if let Some((space, distance)) = grid.near_space(pin)
            && best.is_none_or(|(_, _, d)| distance < d - SLACK)
        {
            best = Some((index, space, distance));
        }
    }
    let (index, space, _) = best?;
    if !double {
        return Some((index, Place { first: space, double: false }));
    }
    let grid = grids.get(index)?;
    let column = space.saturating_sub(1) % 2;
    let mut pair: Option<(Place, f64)> = None;
    for place in grid.places(true).filter(|p| p.first.saturating_sub(1) % 2 == column) {
        let far = distance(pin, grid.centre(place));
        if pair.is_none_or(|(_, d)| far < d - SLACK) {
            pair = Some((place, far));
        }
    }
    pair.map(|(place, _)| (index, place))
}

/// A part of a panel that is no enclosure.
#[derive(Clone, Debug)]
pub(super) struct Part {
    pub id: u32,
    pub at: ShapeRef,
    pub word: Word,
    /// The pin on the page (a part is a top-level shape); `None` for one that is not a number on the page, which is no part for the spaces.
    pub pin: Option<P>,
    /// Whether the shape is turned.
    pub turned: bool,
    /// Whether a `GUARD` protects its pin, so that a rule leaves it where it is.
    pub held: bool,
    /// `User.Conflict` is 1.
    pub conflict: bool,
    /// `Prop.Circuit`, cut.
    pub circuit: String,
    /// `Prop.Load`, cut.
    pub load: String,
}

/// The parts of one page: its enclosures and the others, each list in the page's order.
#[derive(Clone, Debug, Default)]
pub(super) struct PageParts {
    pub grids: Vec<Grid>,
    pub parts: Vec<Part>,
}

impl PageParts {
    pub(super) fn grid(&self, id: u32) -> Option<&Grid> {
        self.grids.iter().find(|g| g.id == id)
    }
}

/// How many of each thing the rules may still read in one edit or query (design, "Limits and hostile input"), and whether a limit stopped the reading.
#[derive(Clone, Copy, Debug)]
pub(super) struct Budget {
    enclosures: usize,
    parts: usize,
    symbols: usize,
    pub cut: bool,
}

/// The most top-level shapes of a page a rule reads.
pub(super) const MAX_PAGE_SHAPES: usize = 5_000;
/// The most enclosures, parts and symbols a rule reads.
pub(super) const MAX_ENCLOSURES: usize = 64;
pub(super) const MAX_PARTS: usize = 4_096;
pub(super) const MAX_SYMBOLS: usize = 1_024;

impl Budget {
    pub(super) fn new() -> Budget {
        Budget { enclosures: MAX_ENCLOSURES, parts: MAX_PARTS, symbols: MAX_SYMBOLS, cut: false }
    }

    /// Takes one from `left`; marks the reading cut when none is left.
    fn take(left: &mut usize, cut: &mut bool) -> bool {
        match left.checked_sub(1) {
            Some(rest) => {
                *left = rest;
                true
            }
            None => {
                *cut = true;
                false
            }
        }
    }
}

/// The part's word, when `shape` holds the marker: its own or its master's.
pub(super) fn word_of(reader: &Reader<'_>, at: &ShapeRef, shape: &Shape) -> Option<Word> {
    // A shape with no master and no `User` section of its own holds no marker: the resolver is not asked.
    if shape.master.is_none() && shape.sheet.section(&SectionKey::new("User", None)).is_none() {
        return None;
    }
    let text = text_at(reader, at, &CellAddr::in_row("User", None, RowKey::name("DiaCraftPart"), "Value"))?;
    Word::parse(text.trim())
}

/// The text a cell holds, found through the master; `None` for a cell that holds neither a value nor a formula.
fn text_at(reader: &Reader<'_>, at: &ShapeRef, addr: &CellAddr) -> Option<String> {
    let sheet = SheetRef::Shape(at.clone());
    let found = reader.resolver().resolve(&sheet, addr)?;
    if found.value.cell.is_none() && found.formula.cell.is_none() {
        return None;
    }
    reader.worked().text_of(&sheet, addr, &found)
}

/// A name as the rules show and compare it: its control characters spaces, trimmed and cut to [`MAX_NAME_CHARS`] characters.
pub(super) fn cut_name(text: &str) -> String {
    let clean: String = text
        .trim_start_matches(|c: char| c.is_whitespace() || c.is_control())
        .chars()
        .take(MAX_NAME_CHARS)
        .map(|c| if c.is_control() || matches!(c, '\u{fffe}' | '\u{ffff}') { ' ' } else { c })
        .collect();
    clean.trim().to_owned()
}

/// The name a Shape Data row `row` of the shape holds, cut.
pub(super) fn shape_data(reader: &Reader<'_>, at: &ShapeRef, row: &str) -> String {
    text_at(reader, at, &CellAddr::in_row("Property", None, RowKey::name(row), "Value")).map_or_else(String::new, |t| cut_name(&t))
}

/// The number the cell holds, when it is finite and within [`MAX_COORD`] of 0.
fn bounded(reader: &Reader<'_>, sheet: &SheetRef, name: &str) -> Option<f64> {
    let n = reader.number(sheet, name);
    (n.is_finite() && n.abs() <= MAX_COORD).then_some(n)
}

/// Whether the angle is a whole turn (or none).
fn no_turn(angle: f64) -> bool {
    angle.is_finite() && (angle / std::f64::consts::TAU - (angle / std::f64::consts::TAU).round()).abs() * std::f64::consts::TAU <= 1.0e-6
}

/// An enclosure's grid: `None` for a `User.Spaces` other than 8, 12 or 24, a box with no area, a box that is not a number on the page, and an enclosure turned or flipped (its spaces
/// are not square to the page).
fn grid_of(reader: &Reader<'_>, at: &ShapeRef, id: u32) -> Option<Grid> {
    let sheet = SheetRef::Shape(at.clone());
    let count = reader.addr_number(&sheet, &CellAddr::in_row("User", None, RowKey::name("Spaces"), "Value"));
    let spaces = [8_u32, 12, 24].into_iter().find(|n| (count - f64::from(*n)).abs() <= SLACK)?;
    let (width, height) = (bounded(reader, &sheet, "Width")?, bounded(reader, &sheet, "Height")?);
    if width <= SLACK || height <= SLACK || !no_turn(reader.number(&sheet, "Angle")) {
        return None;
    }
    if reader.number(&sheet, "FlipX") != 0.0 || reader.number(&sheet, "FlipY") != 0.0 {
        return None;
    }
    let left = bounded(reader, &sheet, "PinX")? - bounded(reader, &sheet, "LocPinX")?;
    let bottom = bounded(reader, &sheet, "PinY")? - bounded(reader, &sheet, "LocPinY")?;
    // The whole box is within the page's reach, so that a part moved onto a space never goes past it and an edit is never refused for it.
    let within = |edge: f64| edge.is_finite() && edge.abs() <= MAX_COORD;
    [left, bottom, left + width, bottom + height].into_iter().all(within).then_some(Grid { id, left, bottom, width, height, spaces })
}

/// The part at `at`, of the word `word`.
fn part_of(reader: &Reader<'_>, at: ShapeRef, id: u32, word: Word) -> Part {
    let sheet = SheetRef::Shape(at.clone());
    let pin = bounded(reader, &sheet, "PinX").zip(bounded(reader, &sheet, "PinY"));
    let angle = reader.number(&sheet, "Angle");
    let held = ["PinX", "PinY"].into_iter().any(|name| {
        reader.resolver().resolve(&sheet, &CellAddr::direct(name)).is_some_and(|found| found.formula.cell.is_some_and(diacraft_doc::Cell::is_guarded))
    });
    let conflict = reader.addr_number(&sheet, &CellAddr::in_row("User", None, RowKey::name("Conflict"), "Value"));
    let circuit = if word.is_breaker() || word.is_symbol() { shape_data(reader, &at, "Circuit") } else { String::new() };
    let load = if word.is_breaker() { shape_data(reader, &at, "Load") } else { String::new() };
    Part { id, word, pin, turned: !no_turn(angle), held, conflict: (conflict - 1.0).abs() <= SLACK, circuit, load, at }
}

/// The parts of page `page`: its top-level shapes that hold a marker of the panel, within the budget.
pub(super) fn read_page(reader: &Reader<'_>, doc: &Document, page: u32, budget: &mut Budget) -> PageParts {
    let mut found = PageParts::default();
    let Some(p) = doc.page(page) else { return found };
    if p.shapes.len() > MAX_PAGE_SHAPES {
        budget.cut = true;
    }
    for (index, shape) in p.shapes.iter().take(MAX_PAGE_SHAPES).enumerate() {
        let Ok(index) = u32::try_from(index) else { break };
        let at = ShapeRef { owner: diacraft_doc::Owner::Page(page), path: vec![index] };
        let Some(word) = word_of(reader, &at, shape) else { continue };
        if word == Word::Enclosure {
            if let Some(grid) = grid_of(reader, &at, shape.id)
                && Budget::take(&mut budget.enclosures, &mut budget.cut)
            {
                found.grids.push(grid);
            }
            continue;
        }
        if word.is_symbol() && !Budget::take(&mut budget.symbols, &mut budget.cut) {
            continue;
        }
        if Budget::take(&mut budget.parts, &mut budget.cut) {
            found.parts.push(part_of(reader, at, shape.id, word));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    fn grid(spaces: u32) -> Grid {
        Grid { id: 1, left: 0.0, bottom: 0.0, width: WIDTH, height: FIXED_HEIGHT + ROW_PITCH * f64::from(spaces / 2), spaces }
    }

    fn near(a: P, b: P) -> bool {
        (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9
    }

    #[test]
    fn spaces_are_numbered_from_the_top_odd_on_the_left() {
        let g = grid(12);
        assert!(near(g.middle(1), (1.06, g.height - 1.06)));
        assert!(near(g.middle(2), (2.34, g.height - 1.06)));
        assert!(near(g.middle(11), (1.06, g.height - 1.06 - 5.0 * 0.52)));
        assert!(near(g.middle(12), (2.34, 0.66)), "the last row is 0.66 above the bottom: {:?}", g.middle(12));
        // The sample's 12-space enclosure is 3.4 by 4.32.
        assert!((g.height - 4.32).abs() < 1e-9);
        assert!((grid(8).height - 3.28).abs() < 1e-9);
    }

    #[test]
    fn a_box_twice_as_large_has_spaces_twice_as_far_apart() {
        let mut g = grid(8);
        (g.width, g.height) = (g.width * 2.0, g.height * 2.0);
        assert!(near(g.middle(1), (2.12, g.height - 2.12)));
    }

    #[test]
    fn a_pin_is_aimed_within_half_a_pitch_and_at_the_nearest() {
        let g = [grid(12)];
        let one = g[0].middle(1);
        let aimed = |pin: P, double: bool| aim(&g, pin, double).map(|(_, place)| place.first);
        assert_eq!(aimed((one.0, one.1), false), Some(1));
        assert_eq!(aimed((one.0 + 0.64, one.1 + 0.26), false), Some(1), "half a pitch is in");
        assert_eq!(aimed((one.0, one.1 + 0.27), false), None, "above the first row");
        assert_eq!(aimed((one.0 - 0.65, one.1), false), None, "left of the left column");
        // On the line between two rows, the lower number.
        assert_eq!(aimed((one.0, one.1 - 0.26), false), Some(1));
        // A double-pole breaker: the pair of the column whose common middle is nearest.
        assert_eq!(aimed((one.0, one.1), true), Some(1));
        assert_eq!(aimed(g[0].middle(12), true), Some(10));
        assert_eq!(aimed(g[0].centre(Place { first: 5, double: true }), true), Some(5));
        // Halfway between two pairs, the lower.
        assert_eq!(aimed(g[0].middle(5), true), Some(3));
    }

    #[test]
    fn two_enclosures_take_the_nearer_space() {
        let mut other = grid(8);
        other.id = 2;
        other.left = 1.0;
        let grids = [grid(8), other];
        let pin = (other.middle(1).0 - 0.1, other.middle(1).1);
        assert_eq!(aim(&grids, pin, false).map(|(index, place)| (index, place.first)), Some((1, 1)));
    }

    #[test]
    fn a_name_is_cut_and_cleaned() {
        assert_eq!(cut_name("  Kitchen \n"), "Kitchen");
        assert_eq!(cut_name("a\tb\u{fffe}c"), "a b c");
        assert_eq!(cut_name(&"x".repeat(500)).chars().count(), MAX_NAME_CHARS);
        assert_eq!(cut_name("\u{1}\u{2}"), "");
    }

    #[test]
    fn the_marker_words_are_the_designs() {
        for (word, part) in [
            ("enclosure-8", Word::Enclosure),
            ("enclosure-12", Word::Enclosure),
            ("enclosure-24", Word::Enclosure),
            ("breaker-1", Word::Breaker1),
            ("breaker-2", Word::Breaker2),
            ("filler", Word::Filler),
            ("symbol-1", Word::Symbol1),
            ("symbol-2", Word::Symbol2),
            ("load", Word::Load),
            ("directory", Word::Directory),
        ] {
            assert_eq!(Word::parse(word), Some(part), "{word}");
        }
        for other in ["plant", "bed", "planting-key", "enclosure-6", "Breaker-1", ""] {
            assert_eq!(Word::parse(other), None, "{other}");
        }
    }
}
