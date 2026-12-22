/// The most rows of one section a shape is flattened with: the writer holds a custom shape's path to what a part may hold, and this is past the rows
/// of any shape a person draws.
pub(crate) const MAX_ROWS: usize = 20_000;

/// The most sections of one name (the `Geometry` sections) a shape is flattened with.
pub(crate) const MAX_SECTIONS: usize = 256;

/// The cells that make a shape's frame, which every shape has.
const FRAME: [&str; 6] = ["PinX", "PinY", "LocPinX", "LocPinY", "Width", "Height"];

/// The frame cells that are there only when they are not 0.
const FRAME_IF_SET: [&str; 3] = ["Angle", "FlipX", "FlipY"];

/// The ends of a 1-D shape.
const ENDS: [&str; 4] = ["BeginX", "BeginY", "EndX", "EndY"];

/// The four margins of the text block, written together.
const MARGINS: [&str; 4] = ["TopMargin", "BottomMargin", "LeftMargin", "RightMargin"];

/// The cells of the fill and the line the writer has an attribute for.
const STYLE_CELLS: [&str; 10] = [
    "FillPattern",
    "FillForegnd",
    "FillForegndTrans",
    "FillGradientEnabled",
    "LinePattern",
    "LineWeight",
    "LineColor",
    "LineColorTrans",
    "LineCap",
    "VerticalAlign",
];

/// The cells of a connector that the writer reads or the reader gives back: the route, and the triggers of its two ends.
const ROUTE_CELLS: [&str; 4] = ["ShapeRouteStyle", "ConLineRouteExt", "BegTrigger", "EndTrigger"];

/// The cells of a line's look that a master instance can take from its master and that the writer fingerprints, so that a value another program changes in the file is told from the one DiaCraft
/// wrote ([`Flattener::inherited_look`]). The two of the fill are held so only for no fill or a solid one (a gradient or a hatch is written as a form of its own, from constants).
const INHERITED_LOOK: [&str; 9] =
    ["BeginArrow", "EndArrow", "BeginArrowSize", "EndArrowSize", "LinePattern", "LineColor", "LineCap", "FillPattern", "FillForegnd"];

/// The cells of a shadow, which a shape that has one from a style sheet is given as constants (the copy has no link to the sheet): the writer carries them.
const SHADOW_CELLS: [&str; 14] = [
    "ShdwPattern",
    "ShdwForegnd",
    "ShdwForegndTrans",
    "ShdwOffsetX",
    "ShdwOffsetY",
    "ShdwType",
    "ShdwScaleFactor",
    "ShdwBlur",
    "ShdwObliqueAngle",
    "ShapeShdwType",
    "ShapeShdwOffsetX",
    "ShapeShdwOffsetY",
    "ShapeShdwScaleFactor",
    "ShapeShdwBlur",
];

/// The cells of a line end, which the writer writes for a 1-D shape: the number and the size class of each end.
const ARROW_CELLS: [(&str, &str); 2] = [("BeginArrow", "BeginArrowSize"), ("EndArrow", "EndArrowSize")];

/// Cells that are no loss: the engine writes them by itself (`ResizeMode`), and the file does not need them.
const INERT: [&str; 1] = ["ResizeMode"];

/// The most style sheets along a `TextStyle` chain the audit follows (a chain longer than that is a cycle).
pub(crate) const MOST_STYLE_STEPS: usize = 64;

/// The cells that qualify the text, which the writer has no attribute for.
const TEXT_FORMAT_CELLS: [&str; 3] = ["TextBkgnd", "TextBkgndTrans", "TextDirection"];

/// The sections of a text's rows, which a group's face holds with the group's words.
const TEXT_ROW_SECTIONS: [&str; 4] = ["Character", "Paragraph", "Tabs", "Field"];

/// The cells that place the text block and qualify the text, which a shape that shows a text takes from its master when it holds none of its own.
const TEXT_BLOCK_CELLS: [&str; 10] =
    ["TxtPinX", "TxtPinY", "TxtLocPinX", "TxtLocPinY", "TxtAngle", "TxtWidth", "TxtHeight", "TextBkgnd", "TextBkgndTrans", "TextDirection"];

/// The longest formula of a master or a style sheet that a copy is given beside the value of a style cell: the cost of looking at one is a step for each 64 bytes, and a formula longer than a
/// What a formula of a master says once the shapes it names are the page's ([`Flattener::rebound`]).
enum Named {
    /// It names no shape, or the page's shapes by the same `ID`s.
    Same,
    /// The formula, with each `Sheet.<id>!` naming the page's shape.
    As(String),
    /// It names a shape of the master that nothing of the instance stands for.
    Unbound,
}

    /// The drawing came from a VSDX file (it holds the package data of one): a formula of a member of a group or of a line that the reader works out is said lost, and counted for the save's words
    /// ([`Flattener::own_formulas`]). The check after the save names it for a drawing of any origin.
}

/// Which of the frame formulas a shape has from its master the copy keeps ([`Flattener::inherited_frame_formulas`]).
#[derive(Clone, Copy, PartialEq, Eq)]
enum FrameFormulas {
    /// Every one: a member of a group.
    All,
    /// A `Height` that measures the shape's words alone (`TEXTHEIGHT`): a shape at the top of a page, whose other frame cells are its own places. A classifier's Member is as tall as its words need,
/// What a shape shows that it may not hold itself: its text and its picture (the master's, when the shape holds none).
type Shown = (Option<Arc<diacraft_doc::Text>>, Option<Arc<diacraft_doc::ForeignData>>);

impl Flattener<'_, '_, '_> {
    /// The master an instance has, as the model holds it.
        shape.master.and_then(|id| self.masters.get(&id)).map(|m| Arc::clone(m))
    }

    /// The style the copy of `shape` (at `at`) keeps its three links to: the `Theme` style, when the three links of the shape name it, and none otherwise. **A link the
    /// shape has from the master's shape it stands for counts, on a page that selects a theme** (a theme links the masters' shapes, and an instance keeps no link of
    /// its own), each family by the shape's own link and else the master's (step 3): the copy is the shape another program draws, with no master to ask, and a
    fn carried_link(&self, shape: &Shape, at: &ShapeRef) -> Option<u32> {
        let theme = self.theme?;
        let own = shape.sheet.links;
        if (own.line, own.fill, own.text) == (Some(theme), Some(theme), Some(theme)) {
            return Some(theme);
        }
        if !self.themed_page {
            return None;
        }
        let step = self.look.res.master_step(at).ok().flatten()?;
        let theirs = self.look.res.shape(&step.shape)?.sheet.links;
        let all = [(own.line, theirs.line), (own.fill, theirs.fill), (own.text, theirs.text)];
        all.iter().all(|(own, theirs)| own.or(*theirs) == Some(theme)).then_some(theme)
    }

    /// Whether the copy holds the cell `name` as a constant: it does unless the shape keeps its links (`carried`) and **the cell is the style's**, found along them and
    fn own(&self, at: &SheetRef, carried: Option<u32>, name: &str, work: &mut Work) -> Result<bool, String> {
        if carried.is_none() {
            return Ok(true);
        }
        work.tick(1)?;
        let found = self.look.res.resolve(at, &CellAddr::direct(name));
        Ok(!found.is_some_and(|r| matches!(r.formula.source, Source::Style { .. }) && matches!(r.value.source, Source::Style { .. })))
    }

    /// A number a cell resolves to, as a constant with its unit; `None` when it holds none. **The value itself, not rounded**: the writer writes a length as the
    /// shortest decimal that reads back to it (`diacraft_odg` `lengths.rs`, which takes arithmetic noise for the value), and a value rounded to nine places of an inch
    fn number(&self, at: &SheetRef, name: &str, work: &mut Work) -> Result<Option<Cell>, String> {
        work.tick(1)?;
        let addr = CellAddr::direct(name);
        Ok(match self.look.val(at, &addr) {
            LookVal::Num(n) if n.is_finite() => {
                let Some(value) = Value::from_number(n) else { return Ok(None) };
                let mut cell = Cell::constant(value);
                cell.unit = self.look.res.resolve(at, &addr).and_then(|r| unit_of(&r));
                Some(cell)
            }
            _ => None,
        })
    }

    /// The cell of a line end that is a custom one (254) with the `USE("<master>")` it resolves to, and the value 254: the writer draws a marker of a master it knows by its name (DiaCraft's
    /// filled diamond, `diacraft_odg` `markers.rs`), and a file read again has the formula on the shape as it has it on its master, so that the end is still drawn from the master
    fn with_use(&self, at: &SheetRef, name: &str, cell: Cell) -> Cell {
        const LONGEST_USE: usize = 512;
        if cell.value.as_ref().and_then(Value::number) != Some(254.0) {
            return cell;
        }
        let Some(found) = self.look.res.resolve(at, &CellAddr::direct(name)) else { return cell };
        let Some(FormulaSlot::Local(formula)) = found.formula.cell.map(|c| &c.formula) else { return cell };
        let source = formula.source.trim_start();
        let is_use = source.len() <= LONGEST_USE && source.get(..4).is_some_and(|head| head.eq_ignore_ascii_case("USE("));
        if is_use { Cell::read(Some(&formula.source), Some("254"), cell.unit.as_deref(), None, &mut 64) } else { cell }
    }

    /// The pin of a shape that turns about its centre, as the formula the reader gives it (`Width*0.5`, `Height*0.5`): the copy holds it so, and the writer finds the
    /// pin what the file will give back and carries nothing of it in DiaCraft's extension. A pin anywhere else stays the constant it is.
    fn centred(&self, at: &SheetRef, cell: Cell, size: &str, work: &mut Work) -> Result<Cell, String> {
        let whole = self.num(at, size, work)?;
        let at_centre = cell.value.as_ref().and_then(Value::number).is_some_and(|pin| (pin - whole / 2.0).abs() <= 1e-9 * (1.0 + whole.abs()));
        match (&cell.value, at_centre) {
            (Some(value), true) => Ok(Cell::read(Some(&format!("{size}*0.5")), Some(value.text()), cell.unit.as_deref(), None, &mut 64)),
            _ => Ok(cell),
        }
    }

    /// The number a cell resolves to, 0 when it holds none.
        work.tick(1)?;
        Ok(self.look.num(at, &CellAddr::direct(name), 0.0))
    }

    /// A colour a cell resolves to, as the `#rrggbb` the cell holds.
    fn colour(&self, at: &SheetRef, name: &str, work: &mut Work) -> Result<Option<Cell>, String> {
        work.tick(1)?;
        Ok(self.look.colour(at, &CellAddr::direct(name)).map(|c| Cell::constant(Value::from_text(&format!("#{:02x}{:02x}{:02x}", c.0, c.1, c.2)))))
    }

    fn zero_over_master(&self, at: &ShapeRef, shape: &Shape, name: &str, work: &mut Work) -> Result<bool, String> {
        if !shape.sheet.cells.contains_key(name) {
            return Ok(false);
        }
        work.tick(1)?;
        let Ok(Some(step)) = self.look.res.master_step(at) else { return Ok(false) };
        let Some(master) = self.look.res.shape(&step.shape) else { return Ok(false) };
        Ok(master.sheet.cells.get(name).is_some_and(|cell| {
            matches!(cell.formula, FormulaSlot::Local(_)) || cell.value.as_ref().and_then(Value::number).is_some_and(|n| n != 0.0)
        }))
    }

    /// The sheet of the master shape `shape` is an instance of, when the master holds one shape.
    fn master_sheet(&self, shape: &Shape) -> Option<&Sheet> {
        let master = shape.master.and_then(|id| self.masters.get(&id))?;
        let mut tops = master.shapes.iter();
        match (tops.next(), tops.next()) {
            (Some(only), None) => Some(&*only.sheet),
            _ => None,
        }
    }

    /// Whether the cell `name` of `shape` is the master's and not its own: the copy keeps the link and the master is written into DiaCraft's document file, so a file
    /// read again has the cell through the link and it is no loss. A cell the shape holds itself, or one that comes from a style, is not.
    fn through_link(&self, shape: &Shape, name: &str) -> bool {
        !shape.sheet.cells.contains_key(name) && self.master_sheet(shape).is_some_and(|m| m.cells.contains_key(name))
    }

    /// The style cells of the copy (the fill, the line, the line ends of a 1-D shape, the vertical alignment and the margins of a 2-D one), each a constant of what the shape resolves
    /// to: left out when the copy keeps its links (`carried`) and the style is where the cell is found ([`Self::own`]). `none_chosen` says of the begin and the end whether the shape holds a
    /// line end of its own over a master's: it is written even when it is none, or the file read again would take the master's.
    fn style_cells(
        &self,
        at: &SheetRef,
        carried: Option<u32>,
        one_d: bool,
        none_chosen: [bool; 2],
        sheet: &mut Sheet,
        work: &mut Work,
    ) -> Result<(), String> {
        let mut put = |name: &str, cell: Option<Cell>| {
            if let Some(cell) = cell {
                sheet.cells.insert(CellName::new(name), cell);
            }
        };
        // The fill of a 1-D shape is written too: the inside of a hollow line end takes it, so a connector's fill is part of its look and a save must keep it. ODF's
        // graphic style has the same properties for every shape, which LibreOffice leaves unused on a line or a connector, and DiaCraft's reader gives them back as cells.
        if self.own(at, carried, "FillPattern", work)? {
            put("FillPattern", self.number(at, "FillPattern", work)?);
        }
        if self.own(at, carried, "FillForegnd", work)? {
            put("FillForegnd", self.colour(at, "FillForegnd", work)?);
        }
        if self.own(at, carried, "FillForegndTrans", work)? {
            put("FillForegndTrans", self.number(at, "FillForegndTrans", work)?);
        }
        if self.num(at, "FillGradientEnabled", work)? != 0.0 && self.own(at, carried, "FillGradientEnabled", work)? {
            put("FillGradientEnabled", self.number(at, "FillGradientEnabled", work)?);
        }
        for (name, colour) in [("LinePattern", false), ("LineWeight", false), ("LineColor", true), ("LineColorTrans", false), ("LineCap", false)] {
            if self.own(at, carried, name, work)? {
                put(name, if colour { self.colour(at, name, work)? } else { self.number(at, name, work)? });
            }
        }
        if one_d {
            // A line end the shape resolves to is written, with its size class (the writer draws its own marker for the number and refuses a kind it has no
            // art for, in words): no end is no cell, unless the shape holds it over a master's.
            for ((arrow, size), chosen) in ARROW_CELLS.into_iter().zip(none_chosen) {
                if self.num(at, arrow, work)? != 0.0 {
                    if self.own(at, carried, arrow, work)? {
                        put(arrow, self.number(at, arrow, work)?.map(|cell| self.with_use(at, arrow, cell)));
                    }
                    if self.own(at, carried, size, work)? {
                        put(size, self.number(at, size, work)?);
                    }
                } else if chosen && self.own(at, carried, arrow, work)? {
                    put(arrow, self.number(at, arrow, work)?);
                }
            }
        } else {
            if self.own(at, carried, "VerticalAlign", work)? {
                put("VerticalAlign", self.number(at, "VerticalAlign", work)?);
            }
            // The four margins are written together: the shape has them from the style alone, or it holds one of them (or its master does) and all four are written.
            let mut any = false;
            for name in MARGINS {
                if matches!(self.look.val(at, &CellAddr::direct(name)), LookVal::Num(_)) && self.own(at, carried, name, work)? {
                    any = true;
                }
            }
            if any {
                for name in MARGINS {
                    let cell = self.number(at, name, work)?.unwrap_or_else(|| Cell::constant(Value::from_text("0")).with_unit("IN"));
                    put(name, Some(cell));
                }
            }
        }
        Ok(())
    }

    /// The place of the label of a line or a connector (the engine writes it when it routes one: a label stays upright, so `TxtAngle` turns against the line) is the
    /// shape's own, with its formulas, and it is carried: the file's text has no cell for it, and read without them the label would be drawn along the line (a
    /// Data Flow's label).
    fn label_cells(shape: &Shape, sheet: &mut Sheet, work: &mut Work) -> Result<(), String> {
        for name in LABEL_CELLS {
            work.tick(1)?;
            if let Some(cell) = shape.sheet.cell(name) {
                sheet.cells.insert(CellName::new(name), cell.clone());
            }
        }
        Ok(())
    }

    /// [`Flattener::held_at`] for a group of the file on the page's top level, with what the copies lost that the save before did not say counted in `dropped`.
        &self,
        shape: &Arc<Shape>,
        before: &Flattened,
        dropped: &mut HashMap<Lost, (u64, (u32, u32))>,
        work: &mut Work,
    ) -> Result<Option<Arc<Shape>>, String> {
        let at = ShapeRef::top(Owner::Page(self.page), u32::try_from(self.pos).map_err(|_| "a page has too many shapes".to_owned())?);
        let (copy, lost) = self.held_at(shape, &at, work)?;
        note_lost(dropped, before.said(self.page, shape.id), lost, (self.page, shape.id));
        Ok(copy)
    }

        self.members.is_some_and(|m| m.before.was_flattened(self.page, id))
    }

    /// Notes a member this save flattened.
    fn note(&self, id: u32, lost: Lost) {
        if let Some(members) = self.members {
            members.noted.borrow_mut().push((id, lost));
        }
    }

    /// flattened in their places: the copy when anything changed, and what the flattened members lost.
    fn held_at(&self, shape: &Arc<Shape>, at: &ShapeRef, work: &mut Work) -> Result<(Option<Arc<Shape>>, Lost), String> {
        if at.path.len() > MAX_SHAPE_DEPTH {
            return Err("shapes are nested deeper than the model allows".to_owned());
        }
        let up = shape.has_members() && self.frame_reads_back(at, work)?;
        let mut lost: Lost = 0;
        let copy = constants_with(shape, self.page_held, at.path.len(), work, &mut |place, member, work| {
            let member_at = at.child(u32::try_from(place).map_err(|_| "a group has too many members".to_owned())?);
            if self.page_held.holds(member) && !self.was_flattened(member.id) {
                let (copy, theirs) = self.held_at(member, &member_at, work)?;
                lost |= theirs;
                return Ok(copy);
            }
            if !self.page_held.holds(member) && is_object(member, work)? {
                return Err(OBJECT_NOT_IN_FILE.to_owned());
            }
            let price = work.price(member);
            work.charge(price, price)?;
            let entry = self.shape_at(member, member_at, up, work)?;
            let made = work.price(&entry.flat);
            work.charge(0, made.saturating_sub(price))?;
            self.note(member.id, entry.lost);
            lost |= entry.lost;
            Ok(Some(entry.flat))
        })?;
        Ok((copy, lost))
    }

    /// The shape, flattened, and what it had that is not carried.
        let top = ShapeRef::top(Owner::Page(self.page), u32::try_from(self.pos).map_err(|_| "a page has too many shapes".to_owned())?);
        self.shape_at(shape, top, true, work)
    }

    /// A group: its own frame as the shape holds it and its members, each flattened where it is in the group (the copy of a member has its cells in the group's frame,
    /// as the model has them, with the constants and the formulas of a shape of the file). What a member lost is the group's (a group of new shapes is written
    /// as a `draw:g` holding them).
    fn group_at(&self, shape: &Arc<Shape>, at: &ShapeRef, up: bool, work: &mut Work) -> Result<Entry, String> {
        if at.path.len() > MAX_SHAPE_DEPTH {
            return Err("shapes are nested deeper than the model allows".to_owned());
        }
        let own = SheetRef::Shape(at.clone());
        let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
        for name in FRAME {
            let cell = self.number(&own, name, work)?;
            let cell = match (name, cell) {
                ("LocPinX", Some(c)) => Some(self.centred(&own, c, "Width", work)?),
                ("LocPinY", Some(c)) => Some(self.centred(&own, c, "Height", work)?),
                (_, c) => c,
            };
            if let Some(cell) = cell {
                sheet.cells.insert(CellName::new(name), cell);
            }
        }
    }

    /// The copy of `shape`, which is at `at` in the document (a shape of the page's top level, or a member of a group).
    fn shape_at(&self, shape: &Arc<Shape>, at: ShapeRef, up: bool, work: &mut Work) -> Result<Entry, String> {
        if shape.has_members() {
            return self.group_at(shape, &at, up, work);
        }
        if shape.kind == diacraft_doc::ShapeType::Guide {
            return Ok(guide_copy(shape));
        }
        let shape_ref = at.clone();
        let at = SheetRef::Shape(at);
        let one_d = self.look.res.resolve(&at, &CellAddr::direct("BeginX")).is_some_and(|r| r.value.cell.is_some());
        let marked =
            shape.sheet.sections.iter().any(|s| s.name.as_str() == "User" && s.rows.iter().any(|r| r.name.as_deref() == Some("DiaCraftRoute")));
        let routed = ["ShapeRouteStyle", "ConLineRouteExt"].iter().any(|n| shape.sheet.cell(n).is_some());
        }
        let mut none_chosen = [false; 2];
        if one_d {
            for ((arrow, _), chosen) in ARROW_CELLS.into_iter().zip(&mut none_chosen) {
                *chosen = self.zero_over_master(&shape_ref, shape, arrow, work)?;
            }
        }
        self.style_cells(&at, carried, one_d, none_chosen, &mut sheet, work)?;
        self.cap_of_dash(&at, carried, &mut sheet, work)?;
        if one_d && shape.text.is_some() {
            Self::label_cells(shape, &mut sheet, work)?;
        }
    }

    /// **What the shape shows that its master gives it and it does not hold**: its text (a shape with no `Text` of its own shows its master shape's: the renderer reads it so), the rows that
    /// format the text (a row of `Character`, `Paragraph`, `Tabs` or `Field` that the shape does not hold is its master's, cell by cell), the cells that place the text block, and the picture of a `Foreign` shape
    /// that holds none. The copy holds them as its own, as it holds the geometry it shows: a file read by another program has no master for it to ask, and a DiaCraft read of it has the same shape
    /// by value (the link to the master is kept, and the master rides in DiaCraft's document file). The shape's own text and its own picture are never replaced. Each section and row looked at is a step,
    /// charged before it is merged; a section the master holds more of than a shape may is refused in words, as the geometry's is.
    fn through_master(&self, at: &ShapeRef, shape: &Shape, sheet: &mut Sheet, work: &mut Work) -> Result<Shown, String> {
        let own = (shape.text.clone(), shape.foreign.clone());
        let Ok(Some(step)) = self.look.res.master_step(at) else { return Ok(own) };
        let Some(master) = self.look.res.shape(&step.shape) else { return Ok(own) };
        work.tick(1)?;
    }

    /// The cells of the text block that the master shape holds and the shape does not, put into the copy **when the block they give is not the whole shape** (the default of every shape, which a file says by
    /// having none: a master that holds `TxtPinX` as `Width*0.5` is no block of its own, and an instance of it is given none, so that no instance is given data the file's markup says without it). The block
    /// is judged by what the cells resolve to for this shape, each against its default: the pin at the middle, the size of the shape, the text's pin at the middle of the block, no turn, no background.
    fn text_block_through_master(
        &self,
        at: &ShapeRef,
        shape: &Shape,
        master: &Shape,
        rebind: &Rebind,
        sheet: &mut Sheet,
        work: &mut Work,
    ) -> Result<(), String> {
        let here = SheetRef::Shape(at.clone());
        let inherited: Vec<(&str, &Cell)> = TEXT_BLOCK_CELLS
            .iter()
            .filter(|name| !sheet.cells.contains_key(**name) && !shape.sheet.cells.contains_key(**name))
            .filter_map(|name| master.sheet.cells.get(*name).map(|cell| (*name, cell)))
            .collect();
        work.tick(TEXT_BLOCK_CELLS.len() as u64)?;
        if inherited.is_empty() {
            return Ok(());
        }
        let (width, height) = (self.num(&here, "Width", work)?, self.num(&here, "Height", work)?);
        let (block_width, block_height) = (self.num(&here, "TxtWidth", work)?, self.num(&here, "TxtHeight", work)?);
        // A block cell the shape resolves to nothing for reads as 0 here, so the width and height of a block that is not stated are the shape's.
        let (block_width, block_height) =
            (if block_width == 0.0 { width } else { block_width }, if block_height == 0.0 { height } else { block_height });
        let mut differs = false;
        for (name, _) in &inherited {
            let default = match *name {
                "TxtPinX" => width / 2.0,
                "TxtPinY" => height / 2.0,
                "TxtWidth" => width,
                "TxtHeight" => height,
                "TxtLocPinX" => block_width / 2.0,
                "TxtLocPinY" => block_height / 2.0,
                _ => 0.0,
            };
            let now = self.num(&here, name, work)?;
            differs |= block_differs(now, default);
        }
        if differs {
            for (name, cell) in inherited {
                sheet.cells.insert(CellName::new(name), self.rebound_cell(rebind, cell, work)?);
            }
        }
        Ok(())
    }

    ///
    /// **What the reader works out stays a value** (`frame_too` false): a line has its frame from its ends, and a member of a group whose frame the file does not give back has its place worked out
    /// from the box of the members, so a formula of the frame there is written as its value. The check after the save names it for a drawing of any origin; for a drawing from a VSDX file (`says_lost`) it is counted too ([`Work::formulas_lost`]), for the save to say how many
    /// (the saves of a new group and of a new line are pinned as saying nothing). The frame a member has from its master, and holds no cell of, is another matter: it keeps the master's formulas
    /// ([`Flattener::inherited_frame_formulas`]).
    fn own_formulas(shape: &Shape, frame_too: bool, glued: bool, says_lost: bool, sheet: &mut Sheet, work: &mut Work) -> Result<(), String> {
        for (name, cell) in sheet.cells.iter_mut() {
            let Some(own) = shape.sheet.cells.get(name.as_str()) else { continue };
            if !matches!(own.formula, FormulaSlot::Local(_)) || own.formula.text() == cell.formula.text() {
                continue;
            }
            work.tick(1)?;
            // The ends of a glued line the reader gives back from the file's glue, with the formula it writes for them; any other frame cell of a member or a line is written as its value.
            if glued && ENDS.contains(&name.as_str()) {
                continue;
            }
            if !frame_too && (FRAME.contains(&name.as_str()) || FRAME_IF_SET.contains(&name.as_str()) || ENDS.contains(&name.as_str())) {
                if says_lost {
                    work.formulas_lost = work.formulas_lost.saturating_add(1);
                }
                continue;
            }
            let same = match (own.value.as_ref(), cell.value.as_ref()) {
                (Some(a), Some(b)) => match (a.number(), b.number()) {
                    (Some(x), Some(y)) => (x - y).abs() <= 1e-9 * (1.0 + y.abs()),
                    _ => a.text().eq_ignore_ascii_case(b.text()),
                },
                _ => false,
            };
            let mut kept = own.clone();
            if !same {
                kept.value = cell.value.clone();
                kept.unit = cell.unit.clone();
            }
            *cell = kept;
        }
        Ok(())
    }

    /// **The formulas a shape's style cells have from its master or its style sheets stay**. The copy holds each style cell as the constant the shape resolves to, so a formula
    /// formula, which the writer carries in DiaCraft's data on the shape's style as it carries the shape's own ([`Flattener::own_formulas`]).
    ///
    /// **Not every formula goes with the shape.** One that is only a number or the `RGB(r,g,b)` of the colour it shows is no more than the constant ([`keeps_style_formula`]). One that names the theme
    fn inherited_formulas(&self, at: &SheetRef, sheet: &mut Sheet, work: &mut Work) -> Result<(), String> {
        for (name, cell) in sheet.cells.iter_mut() {
            if !is_style_cell(name.as_str()) || matches!(cell.formula, FormulaSlot::Local(_)) {
                continue;
            }
            work.tick(1)?;
            let Some(found) = self.look.res.resolve(at, &CellAddr::direct(name.as_str())) else { continue };
            if !matches!(found.formula.source, Source::Master(_) | Source::Style { .. }) {
                continue;
            }
            let Some(FormulaSlot::Local(formula)) = found.formula.cell.map(|c| &c.formula) else { continue };
            if formula.source.len() > MOST_INHERITED_FORMULA {
                continue;
            }
            work.tick(1 + u64::try_from(formula.source.len() / 64).unwrap_or(0))?;
            if names_what_the_copy_lacks(&formula.source) {
                continue;
            }
            // A formula of the master that names the master's shapes names the instance's; one of a style sheet names no shape of a page, and a shape nothing stands for is the constant.
            let formula = if mentions(&formula.source, "sheet.") {
                let Some(rebind) = &found.rebind else { continue };
                match self.rebound(rebind, &formula.source, work)? {
                    Named::Same => FormulaSlot::Local(Arc::clone(formula)),
                    Named::As(text) => Cell::with_formula(&text, None).formula,
                    Named::Unbound => continue,
                }
            } else {
                FormulaSlot::Local(Arc::clone(formula))
            };
            let kept = Cell { formula, ..cell.clone() };
            if keeps_style_formula(&kept) {
                *cell = kept;
            }
        }
        Ok(())
    }

    /// **The frame a member of a group, or a group, has from its master stays the master's formulas**. A member of a group master's instance
    /// holds no frame cell of its own: its place and size are formulas of the master (a BPMN task's marker 0.2 inch square, `GUARD(0.2*IF(Sheet.5!DropOnPageScale>0,...))`, and its name's block 0.1 inch
    /// member is) and takes the master's formula, naming the shapes of the instance ([`Flattener::rebound`]), which the writer carries in DiaCraft's data on the member's style (a group's, in its
    /// entry of DiaCraft's document file). A formula that is a number stays its value, as does one that asks the theme, one that names a master shape nothing of the instance stands for and one longer
    /// than [`MOST_INHERITED_FORMULA`].
    fn inherited_frame_formulas(&self, at: &SheetRef, sheet: &mut Sheet, which: FrameFormulas, work: &mut Work) -> Result<(), String> {
        for name in FRAME.into_iter().chain(FRAME_IF_SET) {
            if which == FrameFormulas::MeasuredHeight && name != "Height" {
                continue;
            }
            let Some(cell) = sheet.cells.get_mut(name) else { continue };
            // A pin at the centre may already have a formula generated by `centred`. Its source in the model decides what to carry.
            work.tick(1)?;
            let Some(found) = self.look.res.resolve(at, &CellAddr::direct(name)) else { continue };
            if !matches!(found.formula.source, Source::Master(_)) {
                continue;
            }
            let Some(FormulaSlot::Local(formula)) = found.formula.cell.map(|c| &c.formula) else { continue };
            if formula.source.len() > MOST_INHERITED_FORMULA {
                continue;
            }
            work.tick(1 + u64::try_from(formula.source.len() / 64).unwrap_or(0))?;
            if names_what_the_copy_lacks(&formula.source) || formula.source.trim().parse::<f64>().is_ok() {
                continue;
            }
            if which == FrameFormulas::MeasuredHeight && !mentions(&formula.source, "textheight(") {
                continue;
            }
            let formula = if mentions(&formula.source, "sheet.") {
                let Some(rebind) = &found.rebind else { continue };
                match self.rebound(rebind, &formula.source, work)? {
                    Named::Same => FormulaSlot::Local(Arc::clone(formula)),
                    Named::As(text) => Cell::with_formula(&text, None).formula,
                    Named::Unbound => continue,
                }
            } else {
                FormulaSlot::Local(Arc::clone(formula))
            };
            cell.formula = formula;
        }
        Ok(())
    }

    /// Whether the `Height` of the master shape that `at` stands for measures the shape's words ([`measures_words`]): one look at the master, and a step for each 64 bytes of the formula it holds,
    /// charged before the formula is read. A shape whose master holds no formula there costs no step.
    fn master_height_measures_words(&self, at: &ShapeRef, work: &mut Work) -> Result<bool, String> {
        let Ok(Some(step)) = self.look.res.master_step(at) else { return Ok(false) };
        let Some(master) = self.look.res.shape(&step.shape) else { return Ok(false) };
        let Some(formula) = master.sheet.cell("Height").and_then(|cell| cell.formula.text()) else { return Ok(false) };
        work.tick(1 + u64::try_from(formula.len().min(MOST_INHERITED_FORMULA) / 64).unwrap_or(0))?;
        Ok(measures_words(formula))
    }

    /// step for each cell of each group and no more). A step for each cell.
    fn frame_reads_back(&self, at: &ShapeRef, work: &mut Work) -> Result<bool, String> {
        let sheet = SheetRef::Shape(at.clone());
        let mut numbers = [0.0; 6];
        for (slot, name) in numbers.iter_mut().zip(["Width", "Height", "LocPinX", "LocPinY", "PinX", "PinY"]) {
            *slot = self.num(&sheet, name, work)?;
        }
        Ok(diacraft_odg::group_frame_reads_back(numbers))
    }

    /// **A dash's form follows the cap** (a flat cap draws each mark a weight longer and each gap a weight shorter), so the dash a style names is the form of the cap the style has. A shape that
    /// follows the `Theme` style takes the cap from it (the copy holds no cell the style gives, [`Flattener::own`], and the writer cannot work out what `THEMEVAL` gives), so the shape's own
    /// dash of the table (a `LinePattern` of 2 to 23 the copy holds) would be named for the round cap that a file with no cap says, and a program that draws butt where the file states none draws it
    /// a weight short. **The copy then holds the cap it resolves to**, written as the cap of the style that names the dash.
    fn cap_of_dash(&self, at: &SheetRef, carried: Option<u32>, sheet: &mut Sheet, work: &mut Work) -> Result<(), String> {
        if carried.is_none() || sheet.cells.contains_key("LineCap") {
            return Ok(());
        }
        let dashed = sheet
            .cells
            .get("LinePattern")
            .and_then(|c| c.value.as_ref())
            .and_then(Value::number)
            .is_some_and(|n| n.fract() == 0.0 && (2.0..=23.0).contains(&n));
        if dashed && let Some(cell) = self.number(at, "LineCap", work)? {
            sheet.cells.insert(CellName::new("LineCap"), cell);
        }
        Ok(())
    }

    /// **The line look a connector takes from its master stays the master's**. A connector dropped from a master holds none of its line look: its
    /// master and the root style give it its line ends and their sizes, the pattern, the colour and the cap of the line and the pattern and the colour of the fill. The copy holds each as what the shape
    /// data that the shape holds no cell, or holds its cached value (`diacraft_odg`, `ext/native.rs`). What the shape holds as its own stays its own, and so do a custom line end (254, whose `USE`
    /// names the master that draws it), a value a theme gives, one a style sheet other than the root gives and, for the fill, a gradient or a hatch (written from constants).
    fn inherited_look(&self, at: &ShapeRef, shape: &Shape, sheet: &mut Sheet, work: &mut Work) -> Result<(), String> {
        work.tick(1)?;
        if !matches!(self.look.res.master_step(at), Ok(Some(_))) {
            return Ok(());
        }
        let on = SheetRef::Shape(at.clone());
        let held = |name: &str| sheet.cells.get(name).and_then(|c| c.value.as_ref()).and_then(Value::number);
        let plain_fill = held("FillPattern").is_none_or(|n| n == 0.0 || n == 1.0) && !sheet.cells.contains_key("FillGradientEnabled");
        for name in INHERITED_LOOK {
            if !plain_fill && matches!(name, "FillPattern" | "FillForegnd") {
                continue;
            }
            let Some(cell) = sheet.cells.get_mut(name) else { continue };
            if shape.sheet.cell(name).is_some_and(|own| own.formula != FormulaSlot::Inherit) {
                continue;
            }
            if ARROW_CELLS.iter().any(|(arrow, _)| name == *arrow) && cell.value.as_ref().and_then(Value::number) == Some(254.0) {
                continue;
            }
            work.tick(1)?;
            let Some(found) = self.look.res.resolve(&on, &CellAddr::direct(name)) else { continue };
            let inherited = matches!(found.formula.source, Source::Master(_) | Source::Style { id: 0, .. } | Source::Default);
            let formula = found.formula.cell.and_then(|c| c.formula.text());
            if !inherited || found.reads_theme() || formula.is_some_and(names_what_the_copy_lacks) {
                continue;
            }
            cell.formula = FormulaSlot::Inherit;
        }
        // The file read again states a line end's size on the shape, even one nothing states (size 2, medium) or the theme gives (the copy holds nothing a followed style gives): the copy states it as an
        // inherited cell with the size shown, so that the shape still holds none.
        for (arrow, size) in ARROW_CELLS {
            work.tick(1)?;
            let drawn = sheet.cells.get(arrow).and_then(|c| c.value.as_ref()).and_then(Value::number).is_some_and(|n| n != 0.0);
            if !drawn || sheet.cells.contains_key(size) || shape.sheet.cell(size).is_some() {
                continue;
            }
            let addr = CellAddr::direct(size);
            let from_style_or_default =
                self.look.res.resolve(&on, &addr).is_some_and(|found| matches!(found.formula.source, Source::Style { .. } | Source::Default));
            if !from_style_or_default {
                continue;
            }
            let shown = self.number(&on, size, work)?.and_then(|cell| cell.value).or_else(|| Value::from_number(2.0));
            if let Some(shown) = shown {
                sheet.cells.insert(CellName::new(size), Cell { formula: FormulaSlot::Inherit, ..Cell::constant(shown) });
            }
        }
        Ok(())
    }

    /// makes its markup from its own cells: it holds none of the look it inherits, so another program would draw no line end. The copy holds each such cell as a new connector's copy does
    /// ([`Self::inherited_look`]), and the file read again inherits it still; the members of a group the same way. `None` when the shape and its members hold all the markup needs.
        work.tick(1)?;
        if shape.has_members() {
            if at.path.len() >= MAX_SHAPE_DEPTH {
                return Ok(None);
            }
            let mut copy: Option<Shape> = None;
            for (place, member) in shape.children.iter().enumerate() {
                let member_at = at.child(u32::try_from(place).map_err(|_| "a group has too many members".to_owned())?);
                let Some(new) = self.restated(member, &member_at, work)? else { continue };
                if copy.is_none() {
                    // The first changed member needs a copy of the group and its member list. Its sheet stays shared.
                    let list = (shape.children.len() as u64).saturating_mul(8);
                    work.charge(0, list.saturating_add(size_of::<Shape>() as u64))?;
                }
                // One member for one, in its place: no node among the members moves.
                if let Some(slot) = copy.get_or_insert_with(|| Shape::clone(shape)).children.get_mut(place) {
                    *slot = new;
                }
            }
            return Ok(copy.map(Arc::new));
        }
        let on = SheetRef::Shape(at.clone());
        let one_d = self.look.res.resolve(&on, &CellAddr::direct("BeginX")).is_some_and(|r| r.value.cell.is_some());
        if !one_d || !matches!(self.look.res.master_step(at), Ok(Some(_))) {
            return Ok(None);
        }
        let mut look = Sheet { links: shape.sheet.links, ..Sheet::default() };
        self.style_cells(&on, self.carried_link(shape, at), true, [false; 2], &mut look, work)?;
        self.inherited_look(at, shape, &mut look, work)?;
        let missing: Vec<(&CellName, &Cell)> =
            look.cells.iter().filter(|(name, cell)| cell.formula == FormulaSlot::Inherit && !shape.sheet.cells.contains_key(*name)).collect();
        if missing.is_empty() {
            return Ok(None);
        }
        let price = work.price(shape);
        work.charge(price, price)?;
        let mut copy = Shape::clone(shape);
        let mut counted = copy.counted_sheet();
        for (name, cell) in missing {
            // A sheet at the most cells it may hold takes no more: the file then leaves that part of the look unstated.
            let _ = counted.set_cell(&CellAddr::direct(name.as_str()), cell.clone());
        }
        Ok(Some(Arc::new(copy)))
    }

    /// What the shape holds in its own sheet that no cell above carries, as it is (a cell with its formula, a section whole): the cells the copy was not given by name
    /// (the layer, the text block, the rounded corners, a shadow, the text's background and direction, a user cell) and the sections that are not merged with the master's
    /// (`Property`, `User`, the text's rows, any other). **The cells and sections of the shape's master are not copied**: the copy keeps the link and the writer writes the master
    /// into DiaCraft's document file. The place of a label on a line or a connector that holds no text is the engine's own and is left out: carried, it is written
    /// into the style of every connector (`diacraft:cells`) and read back as the connector's own, which a save of a connector of the file takes out again (`constants`), so
    /// the label cells of a line that stands for a master (or for a member of a group master) are carried, because a copy that leaves them out is read again with the cells its master holds,
    /// and their values are the master's (a text block 1.5 long on a line 150 long at 1:100).
    fn own_rest(shape: &Shape, one_d: bool, sheet: &mut Sheet, work: &mut Work) -> Result<(), String> {
        let labelless = one_d && labelless(shape);
        for (name, cell) in shape.sheet.cells.iter() {
            work.tick(1)?;
            let n = name.as_str();
            if INERT.contains(&n) || sheet.cells.contains_key(name) || is_resolved(n) || (labelless && LABEL_CELLS.contains(&n)) {
                continue;
            }
            sheet.cells.insert(name.clone(), cell.clone());
        }
        for section in &shape.sheet.sections {
            work.tick(1)?;
            if matches!(section.name.as_str(), "Geometry" | "Connection") {
                continue;
            }
            sheet.sections.try_reserve(1).map_err(|_| "there is not enough memory to save the new shapes".to_owned())?;
            sheet.sections.push(Arc::clone(section));
        }
        Ok(())
    }

    /// What a shape has from a style sheet that the file has no attribute for (rounded corners and a shadow): the copy has no link to the sheet, so the cells are given as
    /// constants of what the shape resolves to, unless the shape holds them (its own cells are copied as they are) or its master does (the link gives them).
    ///
    /// with the link. Only a sheet the copy does not keep is taken from: not the root style, which every shape of the copy links, nor the theme style a copy keeps its links to (`carried`).
    fn style_look(&self, at: &SheetRef, shape: &Shape, carried: Option<u32>, sheet: &mut Sheet, work: &mut Work) -> Result<(), String> {
        if !sheet.cells.contains_key("Rounding")
            && !self.through_link(shape, "Rounding")
            && self.num(at, "Rounding", work)? != 0.0
            && let Some(cell) = self.number(at, "Rounding", work)?
        {
            sheet.cells.insert(CellName::new("Rounding"), cell);
        }
        let whole = !sheet.cells.contains_key("ShdwPattern") && !self.through_link(shape, "ShdwPattern");
        if self.num(at, "ShdwPattern", work)? != 0.0 {
            for name in SHADOW_CELLS {
                if sheet.cells.contains_key(name) || self.through_link(shape, name) {
                    continue;
                }
                if !whole {
                    work.tick(1)?;
                    let found = self.look.res.resolve(at, &CellAddr::direct(name));
                    let of_a_sheet = found.is_some_and(|r| matches!(r.value.source, Source::Style { id, .. } if id != 0));
                    if carried.is_some() || !of_a_sheet {
                        continue;
                    }
                }
                let cell = if name == "ShdwForegnd" { self.colour(at, name, work)? } else { self.number(at, name, work)? };
                if let Some(cell) = cell {
                    sheet.cells.insert(CellName::new(name), cell);
                }
            }
        }
        Ok(())
    }

    /// The kind of loss that is left: the text style its text reaches. The cells and sections of the shape's master are not among them: the copy keeps the link and the writer
    /// writes the master into DiaCraft's document file. A style sheet is not: the shape a file gives is linked to a style sheet of its own, which the master's
    fn audit(&self, shape: &Shape, work: &mut Work) -> Result<Lost, String> {
        // The text a shape reaches through the `TextStyle` link of itself and of its master's shape: a style sheet that holds the rows of a run or a paragraph
        let master_sheet = self.master_sheet(shape);
        Ok(if self.text_style_loss(shape, master_sheet, work)? { TEXT_FORMAT } else { 0 })
    }

    /// Whether a style sheet the text of the shape reaches (the `TextStyle` link of the shape, of the shape its master holds, and of each sheet along the
    /// chain, but the root style, whose rows are the defaults of every shape) holds the rows of a run, a paragraph or a tab list, or a cell that qualifies the
    /// text: formatting the copy does not carry. The chain is followed at most [`MOST_STYLE_STEPS`] sheets.
    fn text_style_loss(&self, shape: &Shape, master_sheet: Option<&Sheet>, work: &mut Work) -> Result<bool, String> {
        let starts = [shape.sheet.links.text, master_sheet.and_then(|m| m.links.text)];
        for start in starts.into_iter().flatten() {
            let mut id = start;
            for _ in 0..MOST_STYLE_STEPS {
                if id == 0 {
                    break;
                }
                work.tick(1)?;
                let Some(style) = self.styles.get(&id) else { break };
                let sheet = &style.sheet;
                if sheet.sections.iter().any(|s| matches!(s.name.as_str(), "Character" | "Paragraph" | "Tabs") && !s.rows.is_empty())
                    || TEXT_FORMAT_CELLS.iter().any(|c| sheet.cells.contains_key(*c))
                {
                    return Ok(true);
                }
                id = sheet.links.text.unwrap_or(0);
            }
        }
        Ok(false)
    }

    /// **A formula the copy takes from the shape's master names the shapes of the page**. A formula found on a master says `Sheet.5!DropOnPageScale` for the master's shape 5, the
    /// group, and an instance reads it as its own group (`Resolver::rebind`). The copy holds the cell as its own, and read again as a shape of the page `Sheet.5` is the page's shape 5, which is
    /// writes as values.
    fn rebound(&self, rebind: &Rebind, source: &str, work: &mut Work) -> Result<Named, String> {
        let refs = sheet_refs(source);
        work.tick(refs.len() as u64)?;
        if refs.is_empty() {
            return Ok(Named::Same);
        }
        let mut map: HashMap<u32, u32> = HashMap::new();
        for (_, _, id) in refs {
            if map.contains_key(&id) {
                continue;
            }
            let Some(named) = self.look.res.rebind(rebind, id).and_then(|at| self.look.res.shape(&at)).map(|shape| shape.id) else {
                return Ok(Named::Unbound);
            };
            map.insert(id, named);
        }
        Ok(rewrite_refs(source, &map).map_or(Named::Same, Named::As))
    }

    /// The cell `cell` of the master, as the copy holds it: its formula naming the shapes of the page ([`Flattener::rebound`]), and its value as it is.
    fn rebound_cell(&self, rebind: &Rebind, cell: &Cell, work: &mut Work) -> Result<Cell, String> {
        let FormulaSlot::Local(formula) = &cell.formula else { return Ok(cell.clone()) };
        Ok(match self.rebound(rebind, &formula.source, work)? {
            Named::Same => cell.clone(),
            Named::As(text) => Cell { formula: Cell::with_formula(&text, None).formula, ..cell.clone() },
            Named::Unbound => {
                // Said as the shape's own formulas are (`own_formulas`): the save of a drawing from a VSDX file counts it, and the check after the save names it for a drawing of any origin.
                if self.from_vsdx {
                    work.formulas_lost = work.formulas_lost.saturating_add(1);
                }
                Cell { formula: FormulaSlot::Absent, error: None, ..cell.clone() }
            }
        })
    }

    /// The row `row` of the master with each of its cells so ([`Flattener::rebound_cell`]): the same row when none names a shape.
    fn rebound_row(&self, rebind: &Rebind, row: &Arc<Row>, work: &mut Work) -> Result<Arc<Row>, String> {
        let mut changed: Vec<(CellName, Cell)> = Vec::new();
        for (name, cell) in &row.cells {
            let FormulaSlot::Local(formula) = &cell.formula else { continue };
            if !formula.source.as_bytes().windows("sheet.".len()).any(|w| w.eq_ignore_ascii_case(b"sheet.")) {
                continue;
            }
            let now = self.rebound_cell(rebind, cell, work)?;
            if now.formula.text() != cell.formula.text() || !matches!(now.formula, FormulaSlot::Local(_)) {
                changed.push((name.clone(), now));
            }
        }
        if changed.is_empty() {
            return Ok(Arc::clone(row));
        }
        let mut copy = Row::clone(row);
        copy.cells.extend(changed);
        Ok(Arc::new(copy))
    }

    /// The cell a resolution found at `addr` of `at`, as a cell of its own ([`rebuilt`]); **a formula found on the master names the shapes of the page** ([`Flattener::rebound`]).
    fn rebuilt(&self, at: &SheetRef, addr: &CellAddr, found: &Resolved<'_>, work: &mut Work) -> Result<Cell, String> {
        let cell = rebuilt(found, self.look.worked(at, addr, found));
        match &found.rebind {
            Some(rebind) => self.rebound_cell(rebind, &cell, work),
            None => Ok(cell),
        }
    }

    /// `DisplayMode`, its style cells as a shape's are made ([`Self::style_cells`], a 2-D shape's) and its `Geometry` sections merged with its master's ([`Self::sections`]), each cell the value it works
    /// out to; and, **for a group that shows words**, whose text is those words (its own, or its master's: [`Self::through_master`]) and whose sheet holds the rows that format them (its own `Character`,
    /// `Paragraph`, `Tabs` and `Field` rows with the master's that the text names laid under them, with their formulas) and the cells of its text block, margins and alignment as the values they work out
        let own = SheetRef::Shape(at.clone());
        let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
        let has_geometry = self.look.res.effective_sections(&own, "Geometry").is_some_and(|keys| !keys.is_empty());
        if has_geometry && (self.sections(&own, "Geometry", &mut sheet, work).is_err() || sheet.sections.is_empty()) {
            sheet.sections.clear();
        }
        let drawn = !sheet.sections.is_empty();
        let words = self.words(shape, at, &mut sheet, work)?;
        if !drawn && words.is_none() {
            return Ok(None);
        }
        let block: &[&str] = if words.is_some() { &TEXT_BLOCK_CELLS[..7] } else { &[] };
        let margins: &[&str] = if words.is_some() { &MARGINS } else { &[] };
        for name in FRAME.iter().chain(&FRAME_IF_SET).chain(&["DisplayMode"]).chain(block).chain(margins) {
            if let Some(cell) = self.number(&own, name, work)? {
                sheet.cells.insert(CellName::new(name), cell);
            }
        }
        // A group's figure is no line: no line end is chosen over its master's.
        self.style_cells(&own, None, false, [false; 2], &mut sheet, work)?;
        let mut figure = Shape::new(shape.id);
        figure.kind = shape.kind.clone();
        figure.sheet = Arc::new(sheet);
        figure.text = words;
        Ok(Some(figure))
    }

    /// The words the group `shape` at `at` shows, when they hold anything, with the rows that format them put into `sheet` ([`Self::figure`]): its own text rows, and the master's that the text names
    /// laid under them ([`Self::through_master`], which also gives the text: the group's own, or its master shape's). A group that shows none has no rows put.
    fn words(&self, shape: &Shape, at: &ShapeRef, sheet: &mut Sheet, work: &mut Work) -> Result<Option<Arc<diacraft_doc::Text>>, String> {
        // A group with no text of its own and no master shows none, and costs no step.
        if shape.text.is_none() && shape.master.is_none() && shape.master_shape.is_none() {
            return Ok(None);
        }
        let mut rows = Sheet::default();
        work.tick(shape.sheet.sections.len() as u64)?;
        rows.sections = shape.sheet.sections.iter().filter(|s| TEXT_ROW_SECTIONS.contains(&s.name.as_str())).cloned().collect();
        let (text, _) = self.through_master(at, shape, &mut rows, work)?;
        let holds = |t: &diacraft_doc::Text| t.parts.iter().any(|p| !matches!(p, diacraft_doc::TextPart::Chars(c) if c.is_empty()));
        let Some(text) = text.filter(|t| holds(t)) else { return Ok(None) };
        sheet.sections.extend(rows.sections);
        for (name, cell) in rows.cells.iter() {
            sheet.cells.insert(name.clone(), cell.clone());
        }
        Ok(Some(text))
    }

    /// The sections called `name` that the shape has once its master's are merged in, each with the cells and rows it resolves to, put into `sheet`.
        let res = &self.look.res;
        let keys = match res.effective_sections_within(at, name, MAX_SECTIONS) {
            None => return Ok(()),
            Some(Ok(keys)) => keys,
            Some(Err(count)) => {
                return Err(format!("a new shape has {count} {name} sections, and an .odg save writes at most {MAX_SECTIONS}"));
            }
        };
        for key in keys {
            work.tick(1)?;
            let mut section = Section::new(name, key.ix);
            for flag in ["NoFill", "NoLine", "NoShow", "NoSnap", "NoQuickDrag"] {
                work.tick(1)?;
                let addr = CellAddr { section: Some(key.clone()), row: None, cell: CellName::new(flag) };
                if let Some(found) = res.resolve(at, &addr).filter(|r| r.value.cell.is_some() || r.formula.cell.is_some()) {
                    section.cells.insert(CellName::new(flag), self.rebuilt(at, &addr, &found, work)?);
                }
            }
            // The rows are counted before any is merged, held to what the budget has left: the merge of a section is paid for as it is asked, and a section
            // too long for the budget is the budget's refusal, and one too long for a shape is the shape's.
            let left = usize::try_from(work.cap.saturating_sub(work.steps)).unwrap_or(usize::MAX).min(MAX_ROWS);
            let rows = match res.effective_rows_within(at, &key, left) {
                None => Vec::new(),
                Some(Ok(rows)) => rows,
                Some(Err(count)) => {
                    work.tick(u64::try_from(count).unwrap_or(u64::MAX))?;
                    return Err(format!("a new shape has a {name} section of {count} rows, and an .odg save writes at most {MAX_ROWS}"));
                }
            };
            work.tick(u64::try_from(rows.len()).unwrap_or(u64::MAX))?;
            for effective in rows {
                work.tick(u64::try_from(effective.cells.len()).unwrap_or(u64::MAX))?;
                let mut row = Row { row_type: effective.row_type.clone(), ..Row::default() };
                match &effective.key {
                    RowKey::Ix(ix) => row.ix = Some(*ix),
                    RowKey::Name(n) => row.name = Some(Arc::clone(n)),
                }
                for (cell_name, found) in &effective.cells {
                    let addr = CellAddr { section: Some(key.clone()), row: Some(effective.key.clone()), cell: cell_name.clone() };
                    row.cells.insert(cell_name.clone(), self.rebuilt(at, &addr, found, work)?);
                }
                section.rows.push(Arc::new(row));
            }
            sheet.sections.push(Arc::new(section));
        }
        Ok(())
    }
}

/// The copy of a guide.
///
/// **A guide** holds every cell as a constant of its own (its style links are the root's), so there is nothing to resolve, and the cells it holds
/// (`NonPrinting`, `ShapePermeable...`, the `InfiniteLine` row) are not ones this audit knows and would be said lost: the writer carries them in DiaCraft's
/// extension, with its kind. In the file it is a shape of no size, which another program would draw as a dot with the root's line: **the copy gives it no
/// fill and no line**, so that the file draws nothing (the guide holds none of the two cells, and so draws with the root style's, in no program that draws guides).
fn guide_copy(shape: &Arc<Shape>) -> Entry {
    let mut copy = (**shape).clone();
    let mut counted = copy.counted_sheet();
    for name in ["FillPattern", "LinePattern"] {
        if counted.sheet.cell(name).is_none() {
            // The cells go in as the writers of the model put a cell in, so the nodes of the guide stay after the cell they followed. A sheet at the most cells it may hold
            // takes no more, and the guide is then copied as it is.
            let _ = counted.set_cell(&CellAddr::direct(name), Cell::constant(Value::from_text("0")));
        }
    }
    Entry { flat: Arc::new(copy), lost: 0, style: None }
}

/// Whether the cell `name` is one of the style cells the copy holds as constants (the fill and the line the writer has an attribute for, the line ends and their sizes, the vertical alignment and the
/// margins).
fn is_style_cell(name: &str) -> bool {
    STYLE_CELLS.contains(&name) || MARGINS.contains(&name) || ARROW_CELLS.iter().any(|(arrow, size)| name == *arrow || name == *size)
}

/// Whether `text` holds the `word`, in any case.
fn mentions(text: &str, word: &str) -> bool {
    !word.is_empty() && text.as_bytes().windows(word.len()).any(|w| w.eq_ignore_ascii_case(word.as_bytes()))
}

/// Whether the formula `cell` holds is one the copy keeps beside the value of a style cell: not a formula that is only a number (a master's `LinePattern` of `2` says what the
/// constant says) nor the `RGB(r,g,b)` of the colour the cell shows ([`constant_colour`]), which the file's attribute says whole.
fn keeps_style_formula(cell: &Cell) -> bool {
    let Some(text) = cell.formula.text().map(str::trim) else { return false };
    !text.is_empty() && text.parse::<f64>().is_err() && constant_colour(cell).is_none()
}

/// Whether `formula` measures a shape's words (`TEXTHEIGHT`). A formula longer than the copy would carry ([`MOST_INHERITED_FORMULA`]) is not read at all: a file may hold one of any length, on a
/// master that many shapes stand for.
    formula.len() <= MOST_INHERITED_FORMULA && mentions(formula, "textheight(")
}

/// shape of the instance that stands for it ([`Flattener::rebound`]).
fn names_what_the_copy_lacks(text: &str) -> bool {
    mentions(text, "theme")
}

/// Whether `shape` holds the cell `name` itself, with a formula of its own.
fn holds_own_formula(shape: &Shape, name: &str) -> bool {
    shape.sheet.cells.get(name).is_some_and(|cell| matches!(cell.formula, FormulaSlot::Local(_)))
}

/// Whether the copy is given the cell `name` by what the shape **resolves** to, and not as the shape holds it (the frame, the ends of a segment, the fill, the line, the margins,
/// the line ends and the route's kind): the first pass of [`Flattener::shape_at`] decided whether the copy holds it, and what the shape holds of its own is not put over that.
fn is_resolved(name: &str) -> bool {
    let named = |list: &[&str]| list.contains(&name);
    named(&FRAME)
        || named(&FRAME_IF_SET)
        || named(&ENDS)
        || named(&MARGINS)
        || named(&STYLE_CELLS)
        || named(&ROUTE_CELLS)
        || ARROW_CELLS.iter().any(|(a, s)| name == *a || name == *s)
}

/// Whether a cell of the text block resolves to a number other than the default of the block (the number a file says by having no cell): more than a billionth of one plus the default's size apart. False for
/// equal numbers and for a number that is not one (a comparison with it is false).
fn block_differs(now: f64, default: f64) -> bool {
    (now - default).abs() > 1e-9 * (1.0 + default.abs())
}

/// The section `own` laid over the section `master` of the same name and `IX` (rows and cells merge): the master's rows in their order, each with the cells the shape's row of the same key
/// holds put over them, then the shape's rows that the master has none for. A row or a section the shape deletes (`Del`) is gone, whatever the master holds. The rows of the two are charged before
/// anything is merged, and each row merged by its cells.
fn section_over(master: &Section, own: &Section, work: &mut Work) -> Result<Section, String> {
    work.tick((master.rows.len() as u64).saturating_add(own.rows.len() as u64))?;
    if own.del {
        return Ok(own.clone());
    }
    let name = master.name.as_str();
    let mut out = Section::new(name, own.ix);
    work.tick((master.cells.len() as u64).saturating_add(own.cells.len() as u64))?;
    out.cells = master.cells.clone();
    out.cells.extend(own.cells.iter().map(|(k, v)| (k.clone(), v.clone())));
    out.raw = own.raw.clone();
    out.ext = own.ext.clone();
    let mut by_key: HashMap<RowKey, usize> = HashMap::new();
    by_key.try_reserve(own.rows.len()).map_err(|_| "there is not enough memory to save the new shapes".to_owned())?;
    for (at, row) in own.rows.iter().enumerate() {
        if let Some(key) = row.key(name) {
            by_key.entry(key).or_insert(at);
        }
    }
    let mut used = vec![false; own.rows.len()];
    out.rows
        .try_reserve(master.rows.len().saturating_add(own.rows.len()))
        .map_err(|_| "there is not enough memory to save the new shapes".to_owned())?;
    for row in master.rows.iter() {
        let over = row.key(name).and_then(|key| by_key.get(&key).copied()).and_then(|at| own.rows.get(at).map(|r| (at, r)));
        let Some((at, over)) = over else {
            out.rows.push(Arc::clone(row));
            continue;
        };
        if let Some(flag) = used.get_mut(at) {
            *flag = true;
        }
        work.tick((row.cells.len() as u64).saturating_add(over.cells.len() as u64))?;
        if over.del {
            continue;
        }
        let mut merged = Row::clone(row);
        let before = cell_names(&merged.passthrough, &merged.cells, CellPlace::Row(name));
        merged.cells.extend(over.cells.iter().map(|(k, v)| (k.clone(), v.clone())));
        cells_changed(&mut merged.passthrough, &before, &merged.cells, CellPlace::Row(name));
        if over.row_type.is_some() {
            merged.row_type.clone_from(&over.row_type);
        }
        out.rows.push(Arc::new(merged));
    }
    for (row, used) in own.rows.iter().zip(used) {
        if !used && !row.del {
            out.rows.push(Arc::clone(row));
        }
    }
    // The nodes among the shape's cells and rows follow the cell or the row they followed, in the cells and rows the master's are merged with.
    out.take_places_of(own);
    Ok(out)
}

/// **The attributes and elements that no field reads of the shape's own `Geometry` and `Connection` sections and of their rows**, put on the sections and rows of the copy that
/// cell or the row it followed, a row the master gives going in ahead of the elements that stood after the row before it ([`Section::take_places_of`]). What a master's sections
/// hold stays the master's, which rides in the file as it is. Each section and row of the shape and of the copy that is looked at is a step.
fn own_markup(shape: &Shape, sheet: &mut Sheet, work: &mut Work) -> Result<(), String> {
    // The shape's section of each name and `IX`, the first of a key as a lookup finds it.
    let mut held: HashMap<(&str, Option<u32>), &Section> = HashMap::new();
    for section in shape.sheet.sections.iter().filter(|s| matches!(s.name.as_str(), "Geometry" | "Connection")) {
        work.tick(1)?;
        held.entry((section.name.as_str(), section.ix)).or_insert(section);
    }
    if held.is_empty() {
        return Ok(());
    }
    let marked = |row: &Row| !row.raw.is_empty() || !row.passthrough.is_empty();
    for slot in &mut sheet.sections {
        let Some(own) = held.get(&(slot.name.as_str(), slot.ix)).copied() else { continue };
        work.tick(own.rows.len() as u64)?;
        if own.raw.is_empty() && own.passthrough.is_empty() && !own.rows.iter().any(|row| marked(row)) {
            continue;
        }
        work.tick((own.rows.len() as u64).saturating_add(slot.rows.len() as u64))?;
        let name = own.name.as_str();
        // The first row of a key, as a lookup finds it.
        let mut rows: HashMap<RowKey, &Row> = HashMap::new();
        rows.try_reserve(own.rows.len()).map_err(|_| "there is not enough memory to save the new shapes".to_owned())?;
        for row in own.rows.iter() {
            if let Some(key) = row.key(name) {
                rows.entry(key).or_insert(row);
            }
        }
        let section = Arc::make_mut(slot);
        section.raw = own.raw.clone();
        for row in section.rows.iter_mut() {
            let Some(was) = row.key(name).and_then(|key| rows.get(&key).copied()).filter(|was| marked(was)) else { continue };
            let row = Arc::make_mut(row);
            row.raw = was.raw.clone();
            row.passthrough = was.passthrough.clone();
            let before = cell_names(&row.passthrough, &was.cells, CellPlace::Row(name));
            cells_changed(&mut row.passthrough, &before, &row.cells, CellPlace::Row(name));
        }
        section.take_places_of(own);
    }
    Ok(())
}

/// The cell a resolution found, as a cell of its own: the formula it resolved to when that is the cell's own, and the value this sheet holds, **or `worked`, what a cell
/// that holds a formula and no saved value works out to**: the writer reads the outline and the look from values, and the copy is made for the save and is
/// not the model.
fn rebuilt(found: &Resolved<'_>, worked: Option<Value>) -> Cell {
    let formula = found.formula.cell.map(|c| c.formula.clone()).filter(|f| matches!(f, FormulaSlot::Local(_))).unwrap_or_default();
    Cell { formula, value: worked.or_else(|| found.value.cell.and_then(|c| c.value.clone())), unit: unit_of(found), ..Cell::default() }
}

/// The unit a resolution found: that of the cell that holds the value, else of the cell that holds the formula.
fn unit_of(found: &Resolved<'_>) -> Option<Arc<str>> {
    found.value.cell.and_then(|c| c.unit.clone()).or_else(|| found.formula.cell.and_then(|c| c.unit.clone()))
}

pub(crate) fn ext_without_ids(ext: &diacraft_doc::Ext<diacraft_doc::OdfShape>) -> diacraft_doc::Ext<diacraft_doc::OdfShape> {
    let mut out = ext.clone();
    if ext.get().is_some_and(|d| d.odf.kept.raw.get("xml:id").is_some() || d.odf.kept.raw.get("draw:id").is_some()) {
        let data = out.make_mut();
        data.odf.kept.raw = without_ids(&data.odf.kept.raw);
    }
    out
}

/// `raw` without the ids of the file's own: an id names one element, and a copy is another.
pub(crate) fn without_ids(raw: &RawAttrs) -> RawAttrs {
    if raw.get("xml:id").is_none() && raw.get("draw:id").is_none() {
        return raw.clone();
    }
    RawAttrs::from_pairs(raw.iter().filter(|(name, _)| !matches!(*name, "xml:id" | "draw:id")))
}
