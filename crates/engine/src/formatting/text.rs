//! `text.format`: the Character and Paragraph rows of a shape's text and the text block's `VerticalAlign`.
//!
//! **What each parameter writes**, in a row of the shape's own `Character` or `Paragraph` section (a local row holds the
//! cells it names, and the rest of the row is the master's and the styles'):
//!
//! | Parameter | Cell |
//! |---|---|
//! | `font` | `Character` `Font`: the face's `NameU`; a face the document's font table lacks is added to it |
//! | `size` | `Size`, the points over 72 in inches on paper |
//! | `bold`, `italic`, `underline` | bits 1, 2 and 4 of `Style`, one at a time, the others kept |
//! | `strike` | `Strikethru` 1 or 0 |
//! | `color` | `Color` as `RGB(r,g,b)` with its hex; a theme colour as `THEMEGUARD(THEMEVAL("AccentColor2"))` with the colour it works out to; default as the call `THEMEVAL()` |
//! | `align` | `Paragraph` `HorzAlign`: left 0, center 1, right 2, justify 3, distributed 4 |
//! | `valign` | the shape's `VerticalAlign`: top 0, middle 1, bottom 2 |
//! | `bullet` | `Paragraph` `Bullet`: 0 none, 1 to 7 the marks of the table; a paragraph with no indent is given the hanging form a bulleted one has in files |
//! | `indent` | `Paragraph` `IndLeft`: to the next multiple of a quarter inch up or down, from 0 to 100 inches |
//! | `case` | `Character` `Case`: normal 0, all capitals 1, initial capitals 2, and small capitals as bit 8 of `Style`; the text is not rewritten |
//! | `direction` | `Paragraph` `Flags`: left to right 0, right to left 1 |
//! | `vertical` | the shape's `TextDirection`: across 0, down 1 |
//! | `language` | `Character` `LangID`: a language tag in canonical case, or `x-none` for no language |
//! | `no_proofing` | the shape's `NoProofing`: 1 for Do not check spelling, 0 when cleared, on the shape and never on its runs |
//!
//! Our rule, from the files' own form: a bullet put on a paragraph whose `IndLeft` and `IndFirst` are both 0 also
//! writes `IndLeft` 0.25 and `IndFirst` -0.25 inch, so that the bullet stands at the margin and every line of the text at a quarter inch, as the bulleted
//! paragraphs of files do; a bullet taken off a paragraph that has exactly that form takes it away again; a paragraph with any other indent keeps it.
//!
//! Our rule: no source gives the step: Increase Indent moves `IndLeft` to the next multiple of 0.25 inch above it,
//! Decrease Indent to the next below it, no lower than 0; an indent of 100 inches or more is not increased. Each paragraph moves from its own.
//!
//! Change Case is the dialog's Case box: one of normal, all capitals, initial capitals and small capitals, so
//! choosing one clears the others (`Case` and bit 8 of `Style`). It changes how the letters show and never the stored text.
//!
//! **Whole text or a range.** Without a range, every row the text names (every `cp` for the Character cells, every `pp` for the Paragraph cells),
//! or row 0 when it names none or the shape has no text, is changed: a shape with no text is formatted for the text typed in it next. With a range
//! `start..end` of the shape's characters (counted as `shape.set_text` counts them), only those characters change, and the runs and paragraphs
//! they start or end in are split to give them rows of their own (`runs.rs`). A range holds characters only: a point formats
//! no run, and a paragraph's `align` takes the paragraph the point is in.
//!
//! **A split writes the rows** (see `runs.rs` for the two cases of numbering): every row the text names is a local row of the shape
//! afterwards, in text order when nothing a master or a style holds could be mistaken for it. A row that stays where it is, is not in the range
//! and is local already is left as it is; a row in the range that stays is changed in place; every other row (new, moved, or one a style supplies)
//! is written whole, as a copy of the cells its run's row resolves to with the change. **A row so written past the first holds every cell of
//! ** (`diacraft_doc::root_text::row_cells`): a cell the copy lacks is given the value the renderer assumes, since a reader of
//! the file takes nothing for a row of `IX` 1 or more from the styles.
//!
//! Our rule: a face is looked up in the font table by its name, exactly and then in any case, and the table's spelling is what `Font`
//! holds; a face not in it is added with its name alone (`NameU` is the only attribute MS-VSDX requires). `AsianFont` and
//! `ComplexScriptFont` are left alone: a letter of those scripts reads its own cell.
//!
//! Our rule: a bit that is already as asked, in a `Style` or `Strikethru` that holds a plain number, is not written. A `Style` that is
//! the theme's marker (`THEMEVAL()`) and that the theme cannot answer reads as 0 for the bits kept, so that bold on it writes 1.
//!
//! **Cost.** A text of many runs is formatted in time that grows with the runs and not with their square: the rows of a section are found once for a
//! command and held by `IX`, the cells planned for a shape are found by address, and the rows a split names are held in sets.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::cells_of;
use diacraft_doc::{
    Cell, CellAddr, CellName, Document, EffectiveRow, FaceName, FormulaSlot, Reading, Resolver, RowKey, SectionKey, ShapeRef, SheetRef, Text,
    TextPart, Value,
};
use diacraft_sort::SharedSort as _;

use super::look::{Align, Case, Direction, Indent, Reader, SMALL_CAPS_BIT, VAlign, Val, eval_ctx, row_addr, text_of};
use super::quick::plan_scheme;
use super::runs::{Alloc, Kind, MAX_NAMED_ROWS, number_rows_in_text_order, paragraph_bounds, plan as split, rows_named, too_many_rows};
use super::settings::{
    BulletSize, LineSpacing, MARGIN_CELLS, MAX_BULLET_CHARS, MAX_SCALE_PERCENT, MAX_SPACING_POINTS, MAX_TAB_STOPS, MAX_TEXT_INCHES,
    MIN_SCALE_PERCENT, Position, TabSlots, TabStop, apply_slots, check_in, check_shares, own_tabs, read_row_stops, read_stops, same_place,
    sorted_stops, tab_rows,
};
use super::shape_cells::{Paint, parse_paint};
use super::{Edits, MAX_FACE_NAMES, New, Rgb, holds_row, holds_words, tab_targets, text_targets};
use crate::draw::{Problem, require_shape, shape_mut, shown_parts};
use crate::theme::{ThemePick, follow_page_theme_refs, pick_colour, selection_of};

/// The most a size may be, in points.
pub const MAX_SIZE_POINTS: f64 = 1_000.0;

/// The highest `Bullet` there is a mark for.
pub const MAX_BULLET: u8 = 7;
    fn is_themed(self) -> bool {
        !matches!(self, TextPaint::Colour(_))
    }
}

/// What `text.format` sets; a field left `None` is left alone.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextFormat {
    pub font: Option<String>,
    /// Points.
    pub size: Option<f64>,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub underline: Option<bool>,
    pub strike: Option<bool>,
    pub color: Option<TextPaint>,
    pub align: Option<Align>,
    pub valign: Option<VAlign>,
    /// The bullet of the paragraphs: 0 for none, 1 to 7 the marks of `Bullet`.
    pub bullet: Option<u8>,
    /// A step of Decrease Indent or Increase Indent on the paragraphs.
    pub indent: Option<Indent>,
    /// How the letters are shown: Change Case.
    pub case: Option<Case>,
    /// The reading direction of the paragraphs (`Flags`).
    pub direction: Option<Direction>,
    /// Whether the text runs down the block (`TextDirection`).
    pub vertical: Option<bool>,
    /// Where the runs sit against the baseline (`Pos`).
    pub position: Option<Position>,
    /// The language of the runs (`LangID`): a well-formed tag, written in its canonical case.
    pub language: Option<String>,
    /// Whether the shape's text is left unchecked (`NoProofing`, Do not check spelling): one cell of each shape, not of a run, so a range names its shape.
    pub no_proofing: Option<bool>,
    /// How see-through the runs' colour is (`ColorTrans`), in percent from 0 to 100.
    pub transparency: Option<f64>,
    /// How wide the glyphs are (`FontScale`), in percent from 1 to 600.
    pub scale: Option<f64>,
    /// The space added between letters (`Letterspace`), in points from -1584 to 1584: negative condenses.
    pub spacing: Option<f64>,
    /// The paragraphs' indents (`IndLeft`, `IndRight`, `IndFirst`), in paper inches: set to these, where `indent` steps.
    pub ind_left: Option<f64>,
    pub ind_right: Option<f64>,
    pub ind_first: Option<f64>,
    /// The space before and after the paragraphs (`SpBefore`, `SpAfter`), in points.
    pub space_before: Option<f64>,
    pub space_after: Option<f64>,
    /// The space between the lines of the paragraphs (`SpLine`).
    pub line: Option<LineSpacing>,
    /// The characters of a custom bullet (`BulletStr`); empty is the table's mark.
    pub bullet_chars: Option<String>,
    /// The size of the bullets (`BulletFontSize`).
    pub bullet_size: Option<BulletSize>,
    /// Where the text after a bullet starts (`TextPosAfterBullet`), in paper inches.
    pub text_position: Option<f64>,
    /// The tab stops of the whole text, replacing the stops it has: **one `Tabs` row, the first its text names, which every paragraph names**, and for a
    /// group **the group itself and every shape inside it**.
    pub tabs: Option<Vec<TabStop>>,
    /// Stops each shape gains beside those its own `Tabs` rows hold, a stop at a place a row holds taking that stop's place; for a group, its own stops and these
    /// are the whole list of the group and every shape inside it. Not with `tabs`.
    pub tabs_add: Option<Vec<TabStop>>,
    /// **The slot change of the dialog's list**: the stops the Tabs tab opened with and the stops at OK. Each shape takes `to`'s stop in each slot where
    /// `to` differs from `from` or has a stop `from` had not, loses the stop of each slot past `to`'s end that `from` had, and keeps its own stop in every other slot; a group takes it itself and gives it to every shape
    /// inside it. A text with several `Tabs` rows is read at the first row it names, and keeps one row afterwards. Not with `tabs` or `tabs_add`.
    pub tabs_slots: Option<TabSlots>,
    /// The distance between the default tab stops (`DefaultTabStop`), in paper inches.
    pub default_tab: Option<f64>,
    /// The block's margins (`LeftMargin`, `RightMargin`, `TopMargin`, `BottomMargin`), in points.
    pub margins: [Option<f64>; 4],
}

/// What a shape is to do with tab stops.
#[derive(Clone, Debug)]
enum TabJob {
    /// Hold exactly this list.
    Whole(Arc<[TabStop]>),
    /// Gain these stops beside its own rows'.
    Add(Arc<[TabStop]>),
    /// Take the changed slots of the dialog's list and keep its own stops in the others.
    Slots(Arc<TabSlots>),
}

/// The shapes a command with `tabs` or `tabs_add` gives stops to, besides the shapes it formats otherwise.
struct TabPlan {
    /// Every shape that takes stops, with the `ID` named that it was reached for and whether it is that shape itself, in the order of the walk (a group before its members).
    nodes: Vec<(ShapeRef, u32, bool)>,
    /// The shapes among them that [`text_targets`] does not name: a group with no words of its own, and the groups inside it.
    extra: Vec<ShapeRef>,
}

impl TextFormat {
    /// Whether it sets a cell of a `Character` row.
    fn character(&self) -> bool {
        self.case.is_some()
            || self.font.is_some()
            || self.size.is_some()
            || self.bold.is_some()
            || self.italic.is_some()
            || self.underline.is_some()
            || self.strike.is_some()
            || self.color.is_some()
            || self.position.is_some()
            || self.language.is_some()
            || self.transparency.is_some()
            || self.scale.is_some()
            || self.spacing.is_some()
    }

    /// Whether it sets a cell of a `Paragraph` row.
    fn paragraph(&self) -> bool {
        self.align.is_some()
            || self.bullet.is_some()
            || self.indent.is_some()
            || self.direction.is_some()
            || self.ind_left.is_some()
            || self.ind_right.is_some()
            || self.ind_first.is_some()
            || self.space_before.is_some()
            || self.space_after.is_some()
            || self.line.is_some()
            || self.bullet_chars.is_some()
            || self.bullet_size.is_some()
            || self.text_position.is_some()
    }

    /// Whether it sets a cell of the text block, directly under the shape.
    fn block(&self) -> bool {
        self.valign.is_some()
            || self.vertical.is_some()
            || self.default_tab.is_some()
            || self.no_proofing.is_some()
            || self.margins.iter().any(Option::is_some)
    }

    /// Whether it sets nothing.
    pub fn is_empty(&self) -> bool {
        !self.character() && !self.paragraph() && !self.block() && self.tabs.is_none() && self.tabs_add.is_none() && self.tabs_slots.is_none()
    }

    /// The face's name as it will be written: trimmed, and one a font table can hold.
    fn face(&self) -> Result<Option<String>, Problem> {
        let Some(name) = self.font.as_deref() else { return Ok(None) };
        let name = name.trim();
        diacraft_doc::check_text(name).map_err(|problem| Problem::bad(format!("`font` {problem}")))?;
        if name.chars().any(|c| matches!(c, '\u{fffe}' | '\u{ffff}')) {
            return Err(Problem::bad("`font` must not contain U+FFFE or U+FFFF"));
        }
        Ok(Some(name.to_owned()))
    }

    fn check(&self) -> Result<(), Problem> {
        if let Some(size) = self.size
            && !(size.is_finite() && size > 0.0 && size <= MAX_SIZE_POINTS)
        {
            return Err(Problem::bad(format!("`size` must be more than 0 and at most {MAX_SIZE_POINTS} points")));
        }
        if let Some(bullet) = self.bullet
            && bullet > MAX_BULLET
        {
            return Err(Problem::bad(format!("`bullet` must be from 0 to {MAX_BULLET}: 0 is none and 1 to {MAX_BULLET} are the marks of the table")));
        }
        if self.indent.is_some() && self.ind_left.is_some() {
            return Err(Problem::bad("give `indent` (a step) or `ind_left` (an indent), not both"));
        }
        check_in("transparency", self.transparency, 0.0, 100.0, "percent")?;
        check_in("scale", self.scale, MIN_SCALE_PERCENT, MAX_SCALE_PERCENT, "percent")?;
        check_in("spacing", self.spacing, -MAX_SPACING_POINTS, MAX_SPACING_POINTS, "points")?;
        for (name, value) in [("ind_left", self.ind_left), ("ind_right", self.ind_right), ("ind_first", self.ind_first)] {
            check_in(name, value, -MAX_TEXT_INCHES, MAX_TEXT_INCHES, "inches")?;
        }
        let points = MAX_TEXT_INCHES * 72.0;
        for (name, value) in [("space_before", self.space_before), ("space_after", self.space_after)] {
            check_in(name, value, 0.0, points, "points")?;
        }
        for (name, value) in ["margin_left", "margin_right", "margin_top", "margin_bottom"].into_iter().zip(self.margins) {
            check_in(name, value, 0.0, points, "points")?;
        }
        check_in("text_position", self.text_position, 0.0, MAX_TEXT_INCHES, "inches")?;
        if let Some(step) = self.default_tab
            && !(step.is_finite() && step > 0.0 && step <= MAX_TEXT_INCHES)
        {
            return Err(Problem::bad(format!("`default_tab` must be more than 0 and at most {MAX_TEXT_INCHES} inches")));
        }
        check_shares(self.line, self.bullet_size)?;
        if let Some(chars) = self.bullet_chars.as_deref() {
            if chars.chars().count() > MAX_BULLET_CHARS {
                return Err(Problem::bad(format!("`bullet_chars` must be at most {MAX_BULLET_CHARS} characters")));
            }
            diacraft_doc::check_text(chars).map_err(|problem| Problem::bad(format!("`bullet_chars` {problem}")))?;
        }
        if let Some(language) = self.language.as_deref() {
            diacraft_doc::lang::parse(language)
                .map_err(|problem| Problem::bad(format!("`language` must be a language tag such as en-US: {problem}")))?;
        }
        if self.tabs.is_some() && self.tabs_add.is_some() {
            return Err(Problem::bad("give `tabs` (the stops the text is to have) or `tabs_add` (stops to add), not both"));
        }
        if self.tabs_slots.is_some() && (self.tabs.is_some() || self.tabs_add.is_some()) {
            return Err(Problem::bad(
                "give `tabs_slots` (the dialog's change of its list) or `tabs` (the stops the text is to have) or `tabs_add` (stops to add), not both",
            ));
        }
        for (name, stops) in [("tabs", &self.tabs), ("tabs_add", &self.tabs_add)] {
            if let Some(stops) = stops {
                sorted_stops(name, stops)?;
            }
        }
        if let Some(slots) = &self.tabs_slots {
            sorted_stops("tabs_slots.from", &slots.from)?;
            sorted_stops("tabs_slots.to", &slots.to)?;
        }
        self.face().map(|_| ())
    }
}

/// Sets what `format` names in the text of the shapes `ids` of a page (the shapes inside a group, for a group, and a group's own words when it shows
/// any). `range` is `start`
/// and `end`, in characters of the one shape named. → how many shapes were written to; the document is not touched when that is none.
pub fn format_text(doc: &mut Document, page: u32, ids: &[u32], range: Option<(usize, usize)>, format: &TextFormat) -> Result<usize, Problem> {
    format.check()?;
    if format.is_empty() {
        return Ok(0);
    }
    let shapes = match range {
        Some(_) => vec![single(doc, page, ids)?],
        None => text_targets(doc, page, ids)?,
    };
    // The tab stops each shape is given, and the shapes that are given them and are not formatted otherwise: a group, and the groups inside it.
    let tabs = tab_jobs(doc, page, ids, range, &shapes, format)?;
    // The face the cells will name, and whether the table lacks it.
    let face = format.face()?.map(|wanted| face_in_table(doc, &wanted));
    if let Some((_, true)) = &face
        && doc.fonts.len() >= MAX_FACE_NAMES
    {
        return Err(Problem::failed(format!("the font table holds {MAX_FACE_NAMES} faces already")));
    }
    // A theme colour or default is answered by the page's theme: the shapes follow it, and read it (`shape_cells.rs`).
    let themed = format.color.is_some_and(TextPaint::is_themed) && selection_of(doc, page).is_some_and(|s| s.is_themed());
    if themed {
        // One pass over the places already resolved, charged and capped (`follow_page_theme_refs`).
        follow_page_theme_refs(doc, page, &shapes)?;
    }
    let picked = match format.color {
        Some(TextPaint::Theme(pick)) => Some(pick_colour(doc, page, pick).unwrap_or(Rgb(0, 0, 0)).hex()),
        _ => None,
    };
    let mut edits = Edits::default();
    let mut texts: Vec<(ShapeRef, Vec<TextPart>)> = Vec::new();
    let mut formatted = 0_usize;
    {
        let mut ctx = eval_ctx();
        let reader = Reader::new(doc, &mut ctx);
        let work = Work { doc, reader: &reader, f: format, face: face.as_ref().map(|(name, _)| &**name), picked: picked.as_deref() };
        let jobs = tabs.as_ref().map(|plan| plan.jobs(&reader, doc, format)).transpose()?;
        let job_of = |at: &ShapeRef| jobs.as_ref().and_then(|jobs| jobs.get(&at.path));
        for at in &shapes {
            let real = work.plan_shape(at, range, &mut edits, &mut texts, true, job_of(at))?;
            formatted = formatted.saturating_add(usize::from(real));
            if real && themed {
                let mut scheme = Edits::default();
                plan_scheme(doc, &reader, &SheetRef::Shape(at.clone()), &mut scheme);
                edits.append(scheme);
            }
        }
        // The shapes that take a list of tab stops and nothing else: the groups with no words of their own, and the groups inside them.
        for at in tabs.iter().flat_map(|plan| plan.extra.iter()) {
            let real = work.plan_shape(at, None, &mut edits, &mut texts, false, job_of(at))?;
            formatted = formatted.saturating_add(usize::from(real));
        }
    }
    if formatted == 0 {
        return Ok(0);
    }
    for (at, parts) in texts {
        let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
        // The text's ODF data goes with it (`Text.ext`: the file's paragraphs as it held them, which the writer matches to these by content).
        let ext = shape.text.as_ref().map(|t| t.ext.clone()).unwrap_or_default();
        shape.text = Some(Arc::new(Text { parts, ext }));
    }
    if let Some((name, true)) = face {
        Arc::make_mut(&mut doc.fonts).push(FaceName { name_u: name, raw: Default::default(), ext: Default::default() });
    }
    edits.apply(doc, page)?;
    Ok(formatted)
}

/// The tab stops of the command, for each shape that takes them: none when the command names no stops. With a range, the one shape takes them as they are given.
/// Without, **a group named and every shape inside it, at every depth, groups and shapes with no words among them, take a whole list** (`tabs` as given, and `tabs_add` as the
/// group's own list and the stops given, see [`TabPlan::jobs`]), and a shape named that is no group takes `tabs` or `tabs_add` as it always did.
fn tab_jobs(
    doc: &Document,
    page: u32,
    ids: &[u32],
    range: Option<(usize, usize)>,
    shapes: &[ShapeRef],
    format: &TextFormat,
) -> Result<Option<TabPlan>, Problem> {
    if format.tabs.is_none() && format.tabs_add.is_none() && format.tabs_slots.is_none() {
        return Ok(None);
    }
    if range.is_some() {
        let nodes = shapes.iter().map(|at| (at.clone(), ids.first().copied().unwrap_or(0), false)).collect();
        return Ok(Some(TabPlan { nodes, extra: Vec::new() }));
    }
    let in_text: HashSet<&[u32]> = shapes.iter().map(|at| at.path.as_slice()).collect();
    let reached = tab_targets(doc, page, ids)?;
    let extra = reached.iter().filter(|target| !in_text.contains(target.at.path.as_slice())).map(|target| target.at.clone()).collect();
    let nodes = reached.into_iter().map(|target| (target.at, target.named, target.top)).collect();
    Ok(Some(TabPlan { nodes, extra }))
}

impl TabPlan {
    /// What each shape is to do, by its path. `tabs` goes to every shape as given. `tabs_add` goes to a shape named that holds no members as it always did, and to a **group named**
    /// as a whole list, **the group's own stops with the ones given at the places given taking the place of its own** (ours: census question Q6 (c)), which goes to the group
    /// and to every shape inside it. A list that would pass 60 stops refuses the command in words that name the group.
    fn jobs(&self, reader: &Reader<'_, '_>, doc: &Document, format: &TextFormat) -> Result<HashMap<Vec<u32>, TabJob>, Problem> {
pub(super) fn check_range(start: usize, end: usize, total: usize) -> Result<(), Problem> {
/// The one shape a range is about: a shape, or a group that shows words of its own (an org chart position's). A group that shows none holds no
/// characters of its own and is refused in words.
pub(super) fn single(doc: &Document, page: u32, ids: &[u32]) -> Result<ShapeRef, Problem> {
    let [id] = ids else { return Err(Problem::bad("a range of characters is of one shape: name one shape")) };
    let at = require_shape(doc, page, *id)?;
    if doc.shape(&at).is_some_and(|s| !s.children.is_empty()) && !holds_words(doc, &at) {
        return Err(Problem::bad("a group holds no characters of its own: name a shape inside it"));
    }
    Ok(at)
}

/// The name the font table gives a face, and whether it is to be added.
fn face_in_table(doc: &Document, wanted: &str) -> (Arc<str>, bool) {
    if let Some(found) = doc.fonts.iter().find(|f| &*f.name_u == wanted).or_else(|| doc.fonts.iter().find(|f| f.name_u.eq_ignore_ascii_case(wanted)))
    {
        return (Arc::clone(&found.name_u), false);
    }
    (Arc::from(wanted), true)
}

/// How many characters a text holds.
pub(super) fn total_chars(parts: &[TextPart]) -> usize {
struct Rows<'d> {
    own: HashMap<u32, EffectiveRow<'d>>,
    root: HashMap<u32, EffectiveRow<'d>>,
}

impl<'d> Rows<'d> {
    fn new(res: &Resolver<'d>, sheet: &SheetRef, kind: Kind) -> Rows<'d> {
    fn next_free(&self, parts: &[TextPart], kind: Kind) -> u32 {
    fn copy(&self, ix: u32) -> BTreeMap<CellName, Cell> {
/// What a command works with: the document, the reader of its cells, the format and the face it names.
struct Work<'w, 'd, 'c> {
    doc: &'d Document,
    reader: &'w Reader<'d, 'c>,
    f: &'w TextFormat,
    face: Option<&'w str>,
    /// What a theme colour of the format comes to on the page, as the text its cell holds until the recalculation works it out on the shape.
    picked: Option<&'w str>,
    fn plan_shape(
        let (reader, f) = (self.reader, self.f);
        let mut out: Vec<(&'static str, New)> = Vec::new();
        match kind {
            Kind::Run => {
                self.dialog_run_changes(sheet, base, &mut out);
            }
            Kind::Paragraph => {
                    self.bullet_changes(sheet, base, bullet, &mut out);
                self.dialog_paragraph_changes(sheet, base, &mut out);
            }
    /// (census answer; ours that there is no range of stops, which R6 says is the selected
    /// Census answers (c): the shape's own stops, those of the first `Tabs` row its text names, take the slot
    /// Census answer: each `Tabs` row the shape's text names keeps its stops and
mod indent_tests {
    use super::*;

    /// An indent that a step of a quarter inch does not move stays where it is (a step up from -9E307 inches, or down from 9E307, made its count of quarter inches no
    /// number and came to an infinity, which the write of the cell took for 0; one down from 1E300 gave the same indent back as a step).
}
