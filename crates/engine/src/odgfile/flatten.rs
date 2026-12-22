//! The copy of the drawing an `.odg` save hands the writer: **each shape the file does not hold yet is flattened to what a new shape of an `.odg`
//! is**.
//!
//! The writer (`diacraft_odg::write`) writes a new shape as a native element and nothing else: a plain shape with cells of its own, its outline and its
//! four side connection points, plain text, and the style cells it has a style attribute for. The engine's new shapes are not that: `shape.drop` makes an
//! instance of a master that holds only its pin, a stencil shape links to its style sheet, a text box holds the text-block cells, a shape whose text was
//! formatted holds `Character` and `Paragraph` rows, and `connector.add` writes neither of the two cells the writer reads to tell a connector from a line. So
//! the save works on a **copy** of the document in which each such shape is replaced by its flattened form, and the engine's model is not changed.
//!
//! **What a flattened shape is.**
//!
//! * **Its links to its master kept**, no style-sheet link (the three links are the root style's, 0), and no ids of the file's (`xml:id` and `draw:id`
//!   of a shape's `raw` are never copied: an id names one element). A group's members are copied in the same way.
//! * The frame cells (`PinX` to `Height`, `Angle`, the flips when they are not 0 or hold a formula of the shape's own, and the ends of a 1-D shape), and the style cells the writer has an
//!   attribute for (the fill, the line, the vertical alignment and the margins), **each as a constant of the value the shape resolves to**: found by
//!   inheritance through the master and the styles, a themed colour worked out, a palette index turned into its RGB (`formatting::look`, as the
//!   renderer reads them). **A style cell keeps its formula beside the constant** when the shape holds one itself in a drawing of any kind, or has one from its master or a style
//!   sheet that names nothing the copy lacks (a pattern that follows the shape's data), and the cap of a shape that follows the `Theme` style is held as a constant
//!   when the shape holds a dash of its own, for the dash's form follows the cap (`cap_of_dash`). **The line look a connector takes from its master or the root style stays inherited**
//!   (`inherited_look`): the cell holds the value as an inherited cell (`F="Inh"`), and the writer says in DiaCraft's data that the shape holds none, or its cached value.
//! * The `Geometry` and `Connection` sections (a 1-D shape's too), **merged with the master's**, each cell with the
//!   formula it resolves to and the value this shape holds: the writer recognises a basic shape by the forms `Width*0.5` and `Height`.
//! * A connector (a 1-D shape that is glued, that holds the route marker `connector.add` writes, or that holds a route cell already; not a drawn line that is only glued) has
//!   `ShapeRouteStyle` and `ConLineRouteExt` as the route style the engine draws it in (`draw::path_style`), which is what the writer reads to write
//!   a `draw:connector` and not a `draw:line`; and its marker row of `User`.
//! * Its plain text, `Data1` to `Data3`, foreign data and the attributes and elements of the file's own are as the shape has them: the writer says what
//!   it does not write of the last three ([`diacraft_odg::SaveNote::NewShapeUnwritten`]). A group is copied with its frame cells as constants, its own
//!   other cells and sections as they are (its data, which the document file carries), and each member flattened as a shape of the page is.
//!
//! **Nothing on a new shape is dropped without a word, and almost nothing is dropped at all.** The writer carries what a native
//! element cannot say in DiaCraft's own data on the shape's style (tier 2: every cell and section of the shape's own sheet, and its whole text), so the copy **carries
//! everything the shape holds itself** as it is: rounded corners, a shadow (a shape that has one from a style gets the cells as constants), the text block that is not the whole
//! shape, shape data (`Property` and `User` rows), the layer, the text's background and direction, the `Character`, `Paragraph` and `Tabs` rows, the markers and fields of
//! the text, and any other cell or section. A cell is **carried**, or **inert** (a cell the engine writes by itself and the file does not need: `ResizeMode`, the place of a
//! label on a connector with no text). **Two kinds of loss remain, and are classified and said** ([`KINDS`]): the text formatting a **style sheet** gives the text of a
//! shape or of its master's shape (the copy has no link to the style sheet; writes a shape's text from its own rows, but the common style a style sheet becomes holds graphic properties only, so a sheet's `Character` and `Paragraph` rows have no place in the file yet), and the link to the `Theme` style of
//! a shape whose three links are not that one style.
//!
//! **Which shapes.** A shape the index the engine holds does not know (it is new), and each shape an earlier save flattened whose copy is no longer what a
//! flattening of the model's shape gives (the writer compares the model with the pages as the save before had them, and those pages hold the flattened form):
//! a shape an earlier save flattened that **has not changed since** (the very shape of the model it was made from, in a drawing whose styles, themes and
//! colours are the very ones, whose master is the very master and whose connector is glued and drawn as it was) is given the copy that save made, at a step, and
//! is not flattened again (the review: a drawing of 45,000 new shapes saved, then 10,000 more, was refused, since every save flattened every
//! shape it had ever flattened). A shape of the file as it was read is never touched but for the colours a person chose (`constants`), **but a group of it whose members were all made again**,
//! which the writer writes anew (`written_anew`): it is flattened and named as a new group is. **With no file** (`Basis::Model`), a member of a
//! new group that holds a file's data is such a shape too: a `draw:g` with no attribute holds no data of its own and is new to the save, and its members, flattened with it,
//! lost their links to their style sheets and their styles' parents.
//!
//! **Which masters** (then). The writer writes every master the model holds into DiaCraft's document file, and the copy
//! holds **every master of the model**, the file's own and the ones a drop brought, so that nothing is left out of a save. The copy of a shape **keeps its links to
//! its master** (`master` and `master_shape`, which the writer carries on the shape's own style, and for a group in its entry of the document file), and a file read
//! again has the shape linked to the master the file carries. (Until a later change a drop's masters were left out and the copies linked to none; before a change every
//! master was taken out of every save, the file's own included.)
//!
//! **Cost.** Each shape visited, cell resolved, cell audited, row and cell of a section is a step, held to [`MAX_STEPS`] before the work is done; a section of
//! more than [`MAX_ROWS`] rows or a shape of more than [`MAX_SECTIONS`] sections of one name is refused in words. **Each copy is charged to the memory a save may
//! hold before it is made** ([`Work::charge`]: the shape the model keeps and the copy the save holds, each at what the shape holds, `hold::shape_bytes`). Lookups
//! of a shape's place in the index and in what was flattened are by `ID` in a map. The copy of the document shares everything the save does not change.

use std::cell::RefCell;
use diacraft_doc::{
    Cell, CellAddr, CellName, CellPlace, ColorEntry, Document, FormulaSlot, Links, MAX_SHAPE_DEPTH, Master, Owner, RawAttrs, Rebind, Resolved, Row,
    RowKey, Section, Shape, ShapeList, ShapeRef, SharedVec, Sheet, SheetRef, Source, Style, Theme, Value, cell_names, cells_changed,
    owner_places_after,
};
use diacraft_odg::{ShapeIndex, TEXT_OBJECT_ROW};

use super::hold::Sizer;

mod effects;
mod walk;
use crate::draw::pen::oned::keeps_its_path;
use crate::draw::{PathStyle, Reader as DrawReader, page_mut, path_style, rewrite_refs, sheet_refs};
use crate::formatting::{LookReader, LookVal, look_eval_ctx};
use crate::stencil::number_text;
#[cfg(test)]
pub(crate) use effects::shown_by;
/// The name of the `User` row the reader gives an object DiaCraft cannot draw and has no picture of (`crates/render/src/placeholder.rs`).
/// so a save could only write a plain shape that has lost them: a box that draws nothing when the file is opened again, or a picture that is no longer the object (
/// for the first, B1 for the second). **A text box that holds the frame of an object** is the same case, since the model keeps nothing of the
/// Whether `shape` is an **object**: a foreign shape (a picture frame) that the reader read from a frame that holds an object, or any shape whose text holds the frame of one
    // **A callout, a dimension line and a 3-D scene are no object here** (the owner's ruling Q-ODGCOPY (a), 2026-12-06): they have no entry of the package, and a copy of one is written
// The kinds of what a new shape holds that the writer does not carry: a bit each, in what a flattened shape remembers of what a save said of it. (Bits 1 and 2 were the line ends,
// which the writer writes; bits 4, 8, 32, 128, 256 and 512 were rounded corners, a shadow, a text block that is not the whole shape, shape data, the layer and any other cell
// or section, which the copy carries: the writer carries them in DiaCraft's own data on the shape's style.)
/// copy, what it holds that is not written, and what the copy was made under. See the module documentation ("Which shapes").
    entries: BTreeMap<(u32, u32), Made>,
    inside: BTreeMap<(u32, u32), Lost>,
    context: Option<Context>,
}

impl Flattened {
    /// How many shapes.
    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.entries.len()
    }

    #[cfg(test)]

    fn said(&self, page: u32, shape: u32) -> Lost {
    fn was_flattened(&self, page: u32, shape: u32) -> bool {
struct Context {
    styles: SharedVec<Arc<Style>>,
    sheet: Arc<Sheet>,
}

impl Context {
    fn of(doc: &Document) -> Context {
    fn is(&self, doc: &Document) -> bool {
    sizer: Sizer,
    fn price(&mut self, shape: &Shape) -> u64 {
    fn tick(&mut self, n: u64) -> Result<(), String> {
    fn of_page(self, at: usize) -> Option<PageBasis<'a>> {
/// Flattens the shapes of `doc` that the file `held` does not hold, and those in `before` that changed. See the module documentation. `room` is the memory
/// the copies may take, and `flat_file` says the file is a flat one (`.fodg`).
#[cfg(test)]
    memberless_groups_as_shapes(doc, &mut flat);
fn memberless_groups_as_shapes(doc: &Document, flat: &mut Flat) {
    let Some((page, _, shape)) = found.first() else { return };
    let (n, first_page, first) = (found.len(), *page, *shape);
    let starved = || "there is not enough memory to save the new shapes".to_owned();
    let mut picks: Vec<(usize, Vec<(usize, bool)>)> = Vec::new();
    let mut inside = before.inside.clone();
    let mut gives: Vec<Swaps> = Vec::new();
    let mut swaps: Vec<Swaps> = Vec::new();
    let mut sizes: Vec<usize> = Vec::new();
    let mut kept: BTreeMap<(u32, u32), Made> = BTreeMap::new();
    flat.figures = Arc::new(group_figures(doc, (&look, &draw, &masters), work)?);
    let walked = walk::walk(doc, (&look, &draw, &masters), &mut Work::new(work.cap, work.room))?;
    // The sheets of the bevels are copies the save holds, so they are charged with the others, and they may take what is left of the room.
    (flat.shown_effects, flat.shown_effects_held) = effects::shown_effects(doc, work.room.saturating_sub(work.charged))?;
    work.charge(0, flat.shown_effects_held)?;
    let (no_styles, no_names) = (HashMap::new(), HashMap::new());
    for (at, page) in doc.pages.iter().enumerate() {
        // refuses a page cell it has no attribute for (`odg_flat`), so the copy a save into a flat file is given has none. (A save into a package dropped it too, until
        // A drawing the model writer had saved with the cell, saved again with no edit, then wrote the document file again without it, an edit and a loss.)
        if matches!(held, Basis::File(_, true)) && page.sheet.cell("DrawingSizeType").is_some() {
            sizes.try_reserve(1).map_err(|_| starved())?;
            sizes.push(at);
        }
        let Some(page_held) = held.of_page(at) else { continue };
        let glued: HashSet<u32> = page.connects.iter().map(|c| c.from_sheet).collect();
        let selected = crate::theme::selection_of(doc, page.id).unwrap_or_default();
            let flattened_before = before.entries.get(&(page.id, shape.id));
            if written_as_new(shape, page_held, flattened_before.is_some(), work)? {
                here.try_reserve(1).map_err(|_| starved())?;
                here.push((pos, false));
            } else if let Some(made) = flattened_before {
                // Flattened by an earlier save: the same copy again if nothing it was made from has changed, else flattened anew.
                let current_master = shape.master.and_then(|id| masters.get(&id).copied());
                let mut same = same_context
                    && Arc::ptr_eq(&made.source, shape)
                    && master_same
                    && made.glued == glued.contains(&shape.id)
                    && made.selection == selection;
                        Owner::Page(page.id),
                    same = path_style(&draw, page.id, &at) == style;
                }
                if same {
                    given.try_reserve(1).map_err(|_| starved())?;
                    given.push((pos, Arc::clone(&made.flat)));
                    kept.insert((page.id, shape.id), made.clone());
                    flat.reused = flat.reused.saturating_add(1);
                } else {
                    here.try_reserve(1).map_err(|_| starved())?;
                    here.push((pos, false));
                }
            } else if let Some(walked) = held_again(shape, page_held, before, page.id) {
                here.try_reserve(1).map_err(|_| starved())?;
                here.push((pos, walked));
            } else {
                let mut new = constants(shape, page_held, 1, work)?;
                // A save from the model alone states again what a connector of an `.odg` takes from its master.
                if matches!(page_held, PageBasis::Model) {
                    let one = Flattener {
                        look: &look,
                        draw: &draw,
                        page: page.id,
                        pos,
                        glued: &glued,
                        masters: &masters,
                        styles: &no_styles,
                        theme,
                        themed_page,
                        group_names: &no_names,
                        page_held,
                        from_vsdx,
                        members: None,
                    };
                    let at = ShapeRef::top(Owner::Page(page.id), u32::try_from(pos).map_err(|_| "a page has too many shapes".to_owned())?);
                if let Some(new) = new {
                    swapped.try_reserve(1).map_err(|_| starved())?;
                    swapped.push((pos, new));
                }
            }
        }
        if !here.is_empty() {
            picks.push((at, here));
        }
        if !given.is_empty() {
            gives.push((at, given));
        }
        if !swapped.is_empty() {
            swaps.push((at, swapped));
        }
    }
    if picks.is_empty() && gives.is_empty() && swaps.is_empty() && sizes.is_empty() {
        return Ok(flat);
    }
    let mut out = doc.clone();
    for at in sizes {
        let Some(page) = doc.pages.get(at) else { continue };
    for (at, swapped) in swaps.into_iter().chain(gives) {
        let Some(page) = doc.pages.get(at) else { continue };
    if picks.iter().any(|(_, positions)| !positions.is_empty()) {
        let Some(page) = doc.pages.get(at) else { continue };
        let Some(page_held) = held.of_page(at) else { continue };
        let selected = crate::theme::selection_of(doc, page.id).unwrap_or_default();
        let group_names = new_group_names(page, &positions, page_held, before, work)?;
        let members = Members { before, noted: RefCell::new(Vec::new()) };
                look: &look,
                draw: &draw,
                page: page.id,
                pos,
                glued: &glued,
                masters: &masters,
                styles: &styles,
                theme,
                themed_page,
                group_names: &group_names,
                page_held,
                from_vsdx,
                members: Some(&members),
            };
            if mixed {
                let copy = one.walked_group(shape, before, &mut dropped, work)?;
            note_lost(&mut dropped, before.said(page.id, shape.id), entry.lost, (page.id, shape.id));
/// none. A group's figure that cannot be worked out within a shape's caps (more sections or rows than a save writes) gives none: the group is written as before, its figure riding in its entry.
/// The names the new groups of a page are given (review): a group's data, `ID` and link to a master are found in DiaCraft's
/// The warnings of what new shapes lost that the writer does not carry, by kind: how many shapes lost it, and the first.
/// What the flattening of one shape gave: the copy and what it lost.
struct Entry {
    flat: Arc<Shape>,
    lost: Lost,
    style: Option<PathStyle>,
}

impl Entry {
    fn made(&self, source: &Arc<Shape>, master: Option<Arc<Master>>, glued: bool, selection: [u32; 7]) -> Made {
/// What flattens one shape: the readers of the document, and where the shape is.
struct Flattener<'a, 'd, 'c> {
    look: &'a LookReader<'d, 'c>,
    draw: &'a DrawReader<'d>,
    page: u32,
    pos: usize,
    /// The shapes of the page that are the `FromSheet` of a `Connect` row: the glued ones.
    glued: &'a HashSet<u32>,
    masters: &'a HashMap<u32, &'d Arc<Master>>,
    /// The document's style sheets by `ID`.
    styles: &'a HashMap<u32, &'d Arc<Style>>,
    /// The `ID` of the `Theme` style, when the document has one: a new shape whose three links name it keeps them.
    theme: Option<u32>,
    /// Whether the page selects a theme: a shape that follows the `Theme` style through the master's shape it stands for keeps the links there ([`Flattener::carried_link`]).
    themed_page: bool,
    /// The names the page's new groups are given, by the group's `ID` ([`new_group_names`]).
    group_names: &'a HashMap<u32, Arc<str>>,
    /// What the file holds of the page: a member of a new group that it holds is a shape of the file put into the group (the writer refuses that in its own words).
    page_held: PageBasis<'a>,
    /// What the save knows of the members of groups ([`Members`]), for a save into the file.
    members: Option<&'a Members<'a>>,
    from_vsdx: bool,
    /// and written as the value it holds it would no longer shrink when words are taken away after a reopen.
    MeasuredHeight,
}
/// pattern or a line end ever needs stays the constant it was.
const MOST_INHERITED_FORMULA: usize = 1024;

pub(super) fn measures_words(formula: &str) -> bool {
/// Whether a formula a shape has from its master or a style sheet asks for what the copy no longer has: the theme (`THEMEVAL`, `THEMEGUARD` and the rest, which ask the quick-style cells of a style
/// the copy has no link to). **Another shape of the master (`Sheet.N`, which the instance reads as its own shape's number) is no longer one of them**: the copy names the
    fn master_of(&self, shape: &Shape) -> Option<Arc<Master>> {
    /// file read again holds it on the style, so a variant moves it as it moved a shape that linked the style itself. On a page with no theme such a shape draws as the root style
    /// does, and the copy holds that look as constants, as it did.
    /// not in the shape or in the shape its master holds, in which case the link gives it, now and when the file is read again, and a constant would be the shape's own.
    /// is not the length a metric file gave (2cm came back 2.0000000005cm after a trip through a `.diacraft` drawing).
    /// and not as number 4. Any other cell, a formula that is no `USE` and one longer than a name needs are the constant they were.
    fn num(&self, at: &SheetRef, name: &str, work: &mut Work) -> Result<f64, String> {
    /// Whether the copy must hold the turn or flip `name` of `shape` though it comes to 0: **the shape holds the cell, over a master shape that turns or flips** (
    /// the copy held a turn or a flip only when it was not 0, and an instance that turned its master's turn back to 0 took it again when the file was read).
    fn walked_group(
    fn was_flattened(&self, id: u32) -> bool {
    /// A shape of the file at `at`, left as it is but for the colours a person chose ([`constants`]), with the members the save flattens (new ones, and those an earlier save flattened)
    fn shape(&self, shape: &Arc<Shape>, work: &mut Work) -> Result<Entry, String> {
            if (self.num(&own, name, work)? != 0.0 || self.zero_over_master(at, shape, name, work)? || (formulas && holds_own_formula(shape, name)))
                && let Some(cell) = self.number(&own, name, work)?
            {
                sheet.cells.insert(CellName::new(name), cell);
            }
        }
            Self::own_formulas(shape, true, false, false, &mut sheet, work)?;
            self.inherited_frame_formulas(&own, &mut sheet, FrameFormulas::All, work)?;
        }
        // The nodes of the group's sheet and of the group count the cells and the sections the group had; the copy holds the frame as constants (and their formulas) and the rest as it was, so the
        let owner_nodes = owner_places_after(&shape.passthrough, &shape.sheet, &sheet);
            // is refused as one is there (B1), under the same `Work`. A member the file holds is a shape of the file put into the group, whose element the writer
            // **With no file (`Basis::Model`), a member that holds what a file gave it is left as it is** but for the colours a person chose, as a shape of the page's top level that holds
            // it is: a group that holds no data of a file's of its own (a `draw:g` with no attribute) is new to the save, and its members were flattened with it, which took each
            // off its style sheet, and a member's style off the parent its file gave it (the fill, the line and the shadow `standard` gives went with it).
            // [`Flattener::figure`] resolves; it is never dropped without a word (review).
        Ok(Entry { flat: Arc::new(copy), lost, style: None })
        let connector = one_d && (self.glued.contains(&shape.id) || marked || routed) && !keeps_its_path(self.draw, &shape_ref);
        // **The link to the `Theme` style is carried**: a shape whose three links name it is written as a shape whose automatic style has it as its parent
        // And so the shape that was dropped after `theme.apply` follows `theme.variant` when the file is read again (the copy of it had the root's links
        // and the theme's look as constants, which no variant moves). Then a cell the shape has from the style, and from no cell of its own or of its master's, is left to the
        // link: a constant would be the look of the theme as it was, and would be the shape's own after the file is read again. Links of any other kind are the root's.
        let carried = self.carried_link(shape, &shape_ref);
        let link = carried.unwrap_or(0);
        let mut sheet = Sheet { links: Links { line: Some(link), fill: Some(link), text: Some(link) }, ..Sheet::default() };
        let mut put = |name: &str, cell: Option<Cell>| {
        };
        for name in FRAME {
            let cell = self.number(&at, name, work)?;
            let cell = match (name, cell) {
                ("LocPinX", Some(c)) => Some(self.centred(&at, c, "Width", work)?),
                ("LocPinY", Some(c)) => Some(self.centred(&at, c, "Height", work)?),
                (_, c) => c,
            };
            put(name, cell);
        }
        // The frame's own formulas come back for a 2-D shape: at the top of the page, and as a member of groups that are each read back on the frame the session has (the
        // owner's Q36 (a): every group is, but one whose frame is not numbers or past what the reader reads). A line has its frame from its ends, so theirs are said lost.
        let frame_too = !one_d && up;
        // A turn or a flip is in the copy when it is not 0, when it turns a master's back to 0, and **when the shape holds a formula of its own for it that comes to 0** where its frame's
        // formulas come back: the copy left that cell out, so its formula was lost (`ANGLETOPAR(0 deg, ...)`, the angle of a pin glued to a shape, came back as no `Angle`, and the
        // connection the open works out of it with it). A constant 0, the default, stays out, and the file grows by nothing for it.
        for name in FRAME_IF_SET {
            if self.num(&at, name, work)? != 0.0
                || self.zero_over_master(&shape_ref, shape, name, work)?
                || (frame_too && holds_own_formula(shape, name))
            {
                put(name, self.number(&at, name, work)?);
            }
        }
        if one_d {
            for name in ENDS {
                put(name, self.number(&at, name, work)?);
            let (bx, by) = (self.num(&at, "BeginX", work)?, self.num(&at, "BeginY", work)?);
            let (ex, ey) = (self.num(&at, "EndX", work)?, self.num(&at, "EndY", work)?);
                if let Some(held) = self.number(&at, name, work)?
                    put(name, Some(Cell::read(Some(formula), Some(text), held.unit.as_deref(), None, &mut 64)));
                let height = self.num(&at, "Height", work)?;
                if let Some(held) = self.number(&at, "LocPinY", work)?
                    put("LocPinY", Some(Cell::read(Some(&own.source), Some(value.text()), held.unit.as_deref(), None, &mut 64)));
                }
            }
        // **Every drawing keeps all the shape's own formulas** (a drawing that was not from a VSDX file kept only the theme formulas a palette pick writes, so a fixed colour's
        // `RGB(r,g,b)`, a formula a person typed and the formulas of a pin were values in the file, and the check named them lost), and the formula of a style cell that a master or a style sheet gives it
        // (a pattern, a line end) stays too.
        Self::own_formulas(shape, frame_too, self.glued.contains(&shape.id), self.from_vsdx, &mut sheet, work)?;
        self.inherited_formulas(&at, &mut sheet, work)?;
        if !one_d && (!frame_too || matches!(&at, SheetRef::Shape(r) if r.path.len() > 1)) {
            self.inherited_frame_formulas(&at, &mut sheet, FrameFormulas::All, work)?;
        } else if !one_d && self.master_height_measures_words(&shape_ref, work)? {
            self.inherited_frame_formulas(&at, &mut sheet, FrameFormulas::MeasuredHeight, work)?;
        }
        let mut style = None;
        if connector {
            let found = path_style(self.draw, self.page, &at);
                    .number(&at, name, work)?
        // The sections: the geometry and the connection points, merged with the master's (a line's master may hold points too, which its drop has worked out for the line).
        // **A 1-D shape's connection points are in the copy too**: the writer carries them in DiaCraft's data on the shape's style, and a copy that left them out lost them,
        // so a shape glued by formula to a point of a line had nothing to be glued to after a reopen.
        self.sections(&at, "Geometry", &mut sheet, work)?;
        self.sections(&at, "Connection", &mut sheet, work)?;
        own_markup(shape, &mut sheet, work)?;
        Self::own_rest(shape, one_d, &mut sheet, work)?;
        self.style_look(&at, shape, carried, &mut sheet, work)?;
        sheet.raw = without_ids(&shape.sheet.raw);
        let (text, foreign) = self.through_master(&shape_ref, shape, &mut sheet, work)?;
            self.inherited_look(&shape_ref, shape, &mut sheet, work)?;
        }
        // The sheet is complete: the nodes of the shape's sheet and of the shape count the cells and the sections the shape had, and the copy holds the frame and the style as constants,
        let owner_nodes = owner_places_after(&shape.passthrough, &shape.sheet, &sheet);
        let mut lost = self.audit(shape, work)?;
            lost |= THEME_LINK;
        }
            // As for a group above.
            ext: ext_without_ids(&shape.ext),
        };
        Ok(Entry { flat: Arc::new(copy), lost, style })
        if text.is_none() {
            return Ok((text, foreign));
        }
        let shown = text.as_deref().map_or(&[][..], |t| &t.parts[..]);
                continue;
                    picked.cells.insert(cell_name.clone(), self.rebound_cell(&rebind, cell, work)?);
                        picked.rows.push(self.rebound_row(&rebind, row, work)?);
        }
        Ok((text, foreign))
    /// **The shape's own formulas stay, in a drawing of any kind** (a formula that does not come back is a loss, even when its value does; made it so for a drawing
    /// that was not from a VSDX file, where only the theme's formulas stayed). Each cell of the frame and the style the copy holds as the constant the shape resolves to (so that another program draws the
    /// shape as the drawing has it), and that the shape holds itself with a formula of its own, is the shape's cell, with the value worked out where the shape's own is another (a colour told only by its
    /// case is the same): the writer writes the value in the file's attribute and carries the formula in DiaCraft's data on the shape's style, and the shapes a formula names keep their `ID`s. An evidence
    /// run found 1,808 of 13,267 formulas of VSDX drawings lost on a trip through an `.odg` (`RGB()`, `GUARD`, `Sheet.N!` and the shape's own cells), where the copy held constants; a
    /// sweep of the commands found the same in a new drawing: a fixed colour's `RGB(r,g,b)`, a formula a person typed, the pin `Width*0`.
    /// found on the master or on a style sheet (an ERD relationship's `IF(Prop.Identifying,1,2)` for its pattern, and the formulas of its two line ends over the words of its Shape Data) was lost,
    /// and the line, opened again, no longer followed its data. The cell keeps the constant as its value (the file's attribute says it, so another program draws what DiaCraft does) and takes the
    /// ([`names_what_the_copy_lacks`]) stays the constant it was, and so does one too long to look at ([`MOST_INHERITED_FORMULA`]) and one a style sheet holds that names another shape. **One that
    /// the master holds and that names another shape of the master (`Sheet.N`, which the instance reads as its own shape's number) is kept naming the shape of the instance that stands for it**
    /// ([`Flattener::rebound`]: a member's line pattern that follows the group's shape data, `IF(STRSAME(Sheet.5!Prop.BpmnEventType,...),2,1)`), and stays the constant when
    /// nothing of the instance stands for the shape: those are listed in the report of the task, and are no warning of the save.
    /// narrower than the task, `GUARD(Sheet.5!Width-0.1*...)`), and the copy held each as the constant it resolves to. Read again, the member held those numbers as cells of its own, so a resize of the
    /// group stretched the marker as it stretches a plain shape, where the drawing never saved kept it 0.2 inch. Each such cell keeps the constant as its value (the file's attribute says where the
    /// **Whether the group at `at` is read back on the frame the session has** (the owner's Q36 (a), 2026-12-05): by the box of its members, its face, its turn or the frame its
    /// entry keeps. Every group is but one whose frame is not numbers or past what the reader reads ([`diacraft_odg::group_frame_reads_back`], which the writer judges by too). The formulas of a
    /// member, which name its group's frame or reckon from it, are the session's again when each group round it is ([`Flattener::group_at`] passes that down, so a deep chain of groups costs a
    /// resolves to, so that another program draws the line, and read again the instance held those as cells of its own: it no longer followed its master (a sequence flow's begin end after a change of
    /// its condition), and a save to VSDX wrote them on it. Each such cell of the copy is held as an inherited one (`F="Inh"`) with that value: the writer writes the attribute and says in DiaCraft's
    /// **A connector read from an `.odg` states again the line look it takes from its master**. A save from the model alone leaves such a shape as it was read, and the writer
    fn restated(&self, shape: &Arc<Shape>, at: &ShapeRef, work: &mut Work) -> Result<Option<Arc<Shape>>, String> {
    /// the second save of the same drawing would be an edit (measured: `odg_newsave_more`). It stays the one silent drop of the copy, **for a line that is no instance** ([`labelless`]):
    /// **A shadow whose pattern is the shape's own, or its master's, takes the cells a style sheet gives it too**: the type of the shadow, an inner one among them, was lost
    /// links do not reach, so the text style of the master's shape is a loss ([`Flattener::text_style_loss`]), until the writer writes a style sheet's text rows (a later task: wrote a shape's own).
        // gives the shape's text a look the copy, which has no link, does not carry (the review, parked: only the shape's own sheet and its
        // master's were audited, so a stencil master whose text links to a text style lost its text properties without a word).
    /// another shape or none: a member's corner read the factor of a shape that was not its group (1, so the corner a hundredth of its length at 1:100), a marker's `NoShow` followed the shape data of
    /// another shape, and an abstract class's name was never italic. So each `Sheet.<id>!` in such a formula is made to name the shape of the instance that stands for the master's `<id>`, which the
    /// file gives back with the `ID` it has (a shape of the page keeps its `ID` through a file, and so does a group). A formula that names a master shape nothing of the instance stands for (a member
    /// that was removed) names no shape a page has, and the cell is the constant of its value, as a formula that names a shape that is gone is (`draw::remap`); the save says so with the formulas it
    /// **The figure and the words the group `shape` at `at` draws itself** ([`group_figures`]): a shape of the group's `ID` whose sheet holds its frame and turn, its
    /// to. `None` for a group with neither a `Geometry` that a save can write (one whose sections pass what a save writes of a shape is written as before) nor words.
    fn figure(&self, shape: &Shape, at: &ShapeRef, work: &mut Work) -> Result<Option<Shape>, String> {
    fn sections(&self, at: &SheetRef, name: &str, sheet: &mut Sheet, work: &mut Work) -> Result<(), String> {
        // The master's row holds the nodes it had among its cells: the cells the shape's row adds go in among them as a cell is put in.
/// stand for them (the copy's sections are made again from what the shape resolves to, merged with the master's, and held none). Each element stays after the
    // value, and its face takes the value; a group read from a file and saved into it lost the `RGB(r,g,b)` an org chart family gives it, and the save was an edit of nothing.
    // **The colours of the runs stay as they are**: a `Character` row's `RGB(r,g,b)` was made a constant, since the writer refused a run's cell that holds a formula; it writes
    // the value now and carries the formula in DiaCraft's data, so the formula a person or a master gave a run comes back (an org chart name's colour, read from a file and saved into it, lost its
    // formula and made the save an edit of nothing).
    // second list of them (the first version of this charged neither, and a drawing of 175,000 members whose colours a person had chosen aborted the save).
/// A shape's extension slot without the ids of the file's own among the attributes of its `odf` data (an `.odg` shape keeps its `xml:id` and `draw:id` there since
///): an id names one element, and a copy is another. The rest of the slot is shared with the shape.
