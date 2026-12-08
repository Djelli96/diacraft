//! How a part of a data graphic becomes a shape, and how the shapes are made one graphic (`docs/editing-commands.md`, "Data graphics").
//!
//! A graphic is a group of ordinary shapes. Each member's pin and size are shares of the group's `Width` and `Height`, and each corner of its geometry a share of its own, so a person can
//! resize, restyle or reshape any of them. The strokes are paper lengths. The parts that show a value read the group's `User.DataFraction`.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Links, Row, Section, Shape, ShapeList, ShapeType, Sheet, Value};

use crate::draw::decor::Ink;
use crate::stencil::number_text;

/// The units of a design's field to an inch of paper.
pub const UNITS_PER_INCH: f64 = 96.0;
/// The room between a shape and the graphic below it, in units.
pub(super) const GAP: f64 = 4.0;
/// The size of the letters on a tag, in units: 9 points.
const LETTERS: f64 = 12.0;

/// The share a design that follows a number draws, and the cell the geometry reads it from; whether a design that follows text shows it.
pub(super) struct Share {
    /// The reference to the graphic's `User.DataFraction`, as a member writes it.
    pub reference: String,
    /// What the share is now, from 0 to 1.
    pub value: f64,
    /// Whether the graphic shows the text of a field.
    pub words: bool,
}

/// The reference a member's formula reads the share by.
pub(super) fn share_ref(share: &Share) -> &str {
    &share.reference
}

/// A coordinate as a share of a part's width or height: the formula of the share and what it is now.
#[derive(Clone, Debug)]
struct Co {
    share: String,
    value: f64,
}

impl Co {
    fn fixed(value: f64) -> Co {
        Co { share: number_text(value), value }
    }
}

/// A point of a part: `x` from its left and `y` from its foot.
#[derive(Clone, Debug)]
struct At {
    x: Co,
    y: Co,
}

#[derive(Clone, Debug)]
enum Seg {
    Move(At),
    Line(At),
    /// A circular arc through `via` to `to`.
    Arc {
        to: At,
        via: At,
    },
    /// An ellipse that fills the part.
    Ellipse,
}

/// One part of a graphic: the member it becomes, drawn in a box of the field from its left and top.
#[derive(Clone, Debug)]
pub(super) struct Part {
    /// What the part is (`bar`, `bead-3`): its `User.DiaCraftPart`.
    pub name: String,
    /// The box: left, top, width and height in the units of the field.
    pub frame: (f64, f64, f64, f64),
    path: Vec<Seg>,
    /// The formula under which the geometry is not drawn, and whether it holds now.
    hidden: Option<(String, bool)>,
    pub fill: Option<Ink>,
    pub stroke: Option<(Ink, f64)>,
    /// Flat ends and sharp corners (`LineCap` 1) in place of round ones.
    flat: bool,
    /// The share of the width a text block takes, for the member that shows text.
    pub words: Option<f64>,
}

impl Part {
    pub fn new(name: impl Into<String>, frame: (f64, f64, f64, f64)) -> Part {
        Part { name: name.into(), frame, path: Vec::new(), hidden: None, fill: None, stroke: None, flat: false, words: None }
    }

    pub fn fill(mut self, ink: Ink) -> Part {
        self.fill = Some(ink);
        self
    }

    /// A stroke of `width` units.
    pub fn stroke(mut self, ink: Ink, width: f64) -> Part {
        self.stroke = Some((ink, width));
        self
    }

    pub fn flat(mut self) -> Part {
        self.flat = true;
        self
    }

    /// The share of the width the text takes.
    pub fn words(mut self, share: f64) -> Part {
        self.words = Some(share);
        self
    }

    /// A point given in units of the part, from its left and top.
    fn at(&self, (u, v): (f64, f64)) -> At {
        let (_, _, w, h) = self.frame;
        At { x: Co::fixed(u / w), y: Co::fixed(1.0 - v / h) }
    }

    pub fn start(mut self, p: (f64, f64)) -> Part {
        let at = self.at(p);
        self.path.push(Seg::Move(at));
        self
    }

    pub fn to(mut self, p: (f64, f64)) -> Part {
        let at = self.at(p);
        self.path.push(Seg::Line(at));
        self
    }

    pub fn arc(mut self, to: (f64, f64), via: (f64, f64)) -> Part {
        let (to, via) = (self.at(to), self.at(via));
        self.path.push(Seg::Arc { to, via });
        self
    }

    pub fn line(self, a: (f64, f64), b: (f64, f64)) -> Part {
        self.start(a).to(b)
    }

    /// A path through `points`, left open.
    pub fn open(mut self, points: &[(f64, f64)]) -> Part {
        for (n, p) in points.iter().enumerate() {
            self = if n == 0 { self.start(*p) } else { self.to(*p) };
        }
        self
    }

    /// A path through `points` that comes back to the first.
    pub fn closed(self, points: &[(f64, f64)]) -> Part {
        let first = points.first().copied();
        let path = self.open(points);
        match first {
            Some(first) => path.to(first),
            None => path,
        }
    }

    /// The whole box.
    pub fn rectangle(self) -> Part {
        let (_, _, w, h) = self.frame;
        self.closed(&[(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)])
    }

    /// A circle that fills the box.
    pub fn circle(mut self) -> Part {
        self.path.push(Seg::Ellipse);
        self
    }

    /// A bar from the left edge to the share of the width.
    pub fn bar_from_left(mut self, share: &Share) -> Part {
        let end = Co { share: share.reference.clone(), value: share.value };
        let (left, foot, top) = (Co::fixed(0.0), Co::fixed(0.0), Co::fixed(1.0));
        let corner = |x: &Co, y: &Co| At { x: x.clone(), y: y.clone() };
        self.path = vec![
            Seg::Move(corner(&left, &foot)),
            Seg::Line(corner(&end, &foot)),
            Seg::Line(corner(&end, &top)),
            Seg::Line(corner(&left, &top)),
            Seg::Line(corner(&left, &foot)),
        ];
        self
    }

    /// A column that stands on the foot of the box (and `under` of its height below it) to the share of the height. At a share of nothing it is not drawn.
    pub fn bar_from_foot(mut self, share: &Share, under: f64) -> Part {
        let top = Co { share: share.reference.clone(), value: share.value };
        let (left, right, low) = (Co::fixed(0.0), Co::fixed(1.0), Co::fixed(-under));
        let corner = |x: &Co, y: &Co| At { x: x.clone(), y: y.clone() };
        self.path = vec![
            Seg::Move(corner(&left, &low)),
            Seg::Line(corner(&right, &low)),
            Seg::Line(corner(&right, &top)),
            Seg::Line(corner(&left, &top)),
            Seg::Line(corner(&left, &low)),
        ];
        self.hidden = Some((format!("{}<=0", share.reference), share.value <= 0.0));
        self
    }

    /// The part of a ring from the top clockwise over the share of it, between the radii `outer` and `inner` (shares of the box). Two arcs each way, so that a whole turn draws. At a share of
    /// nothing it is not drawn.
    pub fn ring_arc(mut self, share: &Share, outer: f64, inner: f64) -> Part {
        let point = |radius: f64, part: f64| -> At {
            // The angle from the right, counterclockwise, of the place `part` of the way round the share, which runs clockwise from the top.
            let angle = format!("PI()*0.5-PI()*2*{}*{}", number_text(part), share.reference);
            let turned = std::f64::consts::FRAC_PI_2 - std::f64::consts::TAU * part * share.value;
            let (r, x, y) = (number_text(radius), 0.5 + radius * turned.cos(), 0.5 + radius * turned.sin());
            At { x: Co { share: format!("0.5+{r}*COS({angle})"), value: x }, y: Co { share: format!("0.5+{r}*SIN({angle})"), value: y } }
        };
        self.path = vec![
            Seg::Move(point(outer, 0.0)),
            Seg::Arc { to: point(outer, 0.5), via: point(outer, 0.25) },
            Seg::Arc { to: point(outer, 1.0), via: point(outer, 0.75) },
            Seg::Line(point(inner, 1.0)),
            Seg::Arc { to: point(inner, 0.5), via: point(inner, 0.75) },
            Seg::Arc { to: point(inner, 0.0), via: point(inner, 0.25) },
            Seg::Line(point(outer, 0.0)),
        ];
        self.hidden = Some((format!("{}<=0", share.reference), share.value <= 0.0));
        self
    }

    /// A line from a fixed point (shares from the left and the foot) to one that formulas give.
    pub fn segment(mut self, from: (f64, f64), to: ((String, f64), (String, f64))) -> Part {
        let (x, y) = to;
        self.path = vec![
            Seg::Move(At { x: Co::fixed(from.0), y: Co::fixed(from.1) }),
            Seg::Line(At { x: Co { share: x.0, value: x.1 }, y: Co { share: y.0, value: y.1 } }),
        ];
        self
    }
}

fn constant(value: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(value)))
}

/// A formula and the number it gives now, in the unit `unit`.
fn formula(formula: String, value: f64, unit: &str) -> Cell {
    Cell::with_formula(&formula, Some(Value::from_text(&number_text(value)))).with_unit(unit)
}

fn text_cell(text: &str) -> Cell {
    Cell::with_formula(&format!("\"{text}\""), Some(Value::from_text(text))).with_unit("STR")
}

/// The cell that holds an ink: the call and its value, as the formatting commands write a colour.
fn ink_cell(ink: Ink) -> Cell {
    let (r, g, b) = ink.rgb();
    Cell::with_formula(&format!("RGB({r},{g},{b})"), Some(Value::from_text(&format!("#{r:02x}{g:02x}{b:02x}"))))
}

fn put(sheet: &mut Sheet, name: &str, cell: Cell) {
    sheet.cells.insert(CellName::new(name), cell);
}

/// Adds a section after those the sheet has.
fn add_section(sheet: &mut Sheet, section: Section) {
    sheet.insert_section(sheet.sections.len(), Arc::new(section));
}

fn ix_row(ix: u32, row_type: Option<&str>, cells: Vec<(&str, Cell)>) -> Arc<Row> {
    let mut row = Row { ix: Some(ix), row_type: row_type.map(Arc::from), ..Row::default() };
    for (name, cell) in cells {
        row.cells.insert(CellName::new(name), cell);
    }
    Arc::new(row)
}

/// A `User` row of a graphic or a member: a name and its value cell.
pub(super) fn user_row(name: &str, cell: Cell) -> Arc<Row> {
    let mut row = Row { name: Some(Arc::from(name)), ..Row::default() };
    row.cells.insert(CellName::new("Value"), cell);
    Arc::new(row)
}

/// The `User.<name>` row of a text.
pub(super) fn user_text(name: &str, text: &str) -> Arc<Row> {
    user_row(name, text_cell(text))
}

/// The `User.<name>` row of a number, a constant.
pub(super) fn user_number(name: &str, value: f64) -> Arc<Row> {
    user_row(name, constant(value))
}

/// The `User.<name>` row of a formula and the number it gives now.
pub(super) fn user_formula(name: &str, text: String, value: f64) -> Arc<Row> {
    user_row(name, Cell::with_formula(&text, Some(Value::from_text(&number_text(value)))))
}

fn user_section(rows: Vec<Arc<Row>>) -> Section {
    let mut section = Section::new("User", None);
    for row in rows {
        section.append_row(row);
    }
    section
}

/// A shape linked to the root style, flat, with no fill, line or shadow of its own yet.
fn plain(id: u32, kind: ShapeType) -> Shape {
    let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    for flat in ["Angle", "FlipX", "FlipY", "ResizeMode", "ShdwPattern", "FillPattern", "LinePattern"] {
        put(&mut sheet, flat, constant(0.0));
    }
    Shape { kind, sheet: Arc::new(sheet), ..Shape::new(id) }
}

/// The graphic a member is part of: its `ID`, the field it is drawn in and its size in the page's drawing units.
#[derive(Clone, Copy, Debug)]
pub(super) struct Graphic {
    pub id: u32,
    pub field: (f64, f64),
    pub size: (f64, f64),
}

/// The shape a part becomes, with `ID` `id`.
pub(super) fn member(id: u32, part: &Part, graphic: Graphic) -> Shape {
    let mut shape = plain(id, ShapeType::Shape);
    let sheet = Arc::make_mut(&mut shape.sheet);
    let (left, top, width, height) = part.frame;
    let (fw, fh) = graphic.field;
    let (gw, gh) = graphic.size;
    let g = graphic.id;
    let (across, up) = ((left + width * 0.5) / fw, 1.0 - (top + height * 0.5) / fh);
    let (wide, high) = (width / fw, height / fh);
    put(sheet, "PinX", formula(format!("Sheet.{g}!Width*{}", number_text(across)), gw * across, "IN"));
    put(sheet, "PinY", formula(format!("Sheet.{g}!Height*{}", number_text(up)), gh * up, "IN"));
    put(sheet, "Width", formula(format!("Sheet.{g}!Width*{}", number_text(wide)), gw * wide, "IN"));
    put(sheet, "Height", formula(format!("Sheet.{g}!Height*{}", number_text(high)), gh * high, "IN"));
    let (w, h) = (gw * wide, gh * high);
    put(sheet, "LocPinX", formula("Width*0.5".to_owned(), w * 0.5, "IN"));
    put(sheet, "LocPinY", formula("Height*0.5".to_owned(), h * 0.5, "IN"));
    if let Some(ink) = part.fill {
        put(sheet, "FillPattern", constant(1.0));
        put(sheet, "FillForegnd", ink_cell(ink));
        put(sheet, "FillGradientEnabled", constant(0.0));
    }
    if let Some((ink, units)) = part.stroke {
        put(sheet, "LinePattern", constant(1.0));
        put(sheet, "LineColor", ink_cell(ink));
        put(sheet, "LineWeight", Cell::constant(Value::from_text(&number_text(units / UNITS_PER_INCH))).with_unit("PT"));
        put(sheet, "LineCap", constant(if part.flat { 1.0 } else { 0.0 }));
        put(sheet, "LineColorTrans", constant(0.0));
    }
    add_section(sheet, geometry(part, (w, h)));
    if let Some(share) = part.words {
        text_block(sheet, share, (w, h));
    }
    add_section(sheet, user_section(vec![user_text(super::PART_ROW, &part.name)]));
    shape
}

/// The height of a part's box in its design, for each unit of its width.
fn shape_of_design(part: &Part) -> f64 {
    let (_, _, width, height) = part.frame;
    height / width
}

/// The `Geometry` section of a part whose box is `(width, height)` drawing units.
fn geometry(part: &Part, (w, h): (f64, f64)) -> Section {
    let mut section = Section::new("Geometry", Some(0));
    let flag = |section: &mut Section, name: &str, set: bool| {
        section.cells.insert(CellName::new(name), constant(f64::from(u8::from(set))));
    };
    flag(&mut section, "NoFill", part.fill.is_none());
    flag(&mut section, "NoLine", part.stroke.is_none());
    flag(&mut section, "NoSnap", false);
    flag(&mut section, "NoQuickDrag", false);
    match &part.hidden {
        Some((text, now)) => {
            section.cells.insert(CellName::new("NoShow"), formula(text.clone(), f64::from(u8::from(*now)), "BOOL"));
        }
        None => flag(&mut section, "NoShow", false),
    }
    let x = |c: &Co| formula(format!("Width*({})", c.share), w * c.value, "IN");
    let y = |c: &Co| formula(format!("Height*({})", c.share), h * c.value, "IN");
    for (n, seg) in part.path.iter().enumerate() {
        let ix = u32::try_from(n + 1).unwrap_or(u32::MAX);
        let row = match seg {
            Seg::Move(at) => ix_row(ix, Some("MoveTo"), vec![("X", x(&at.x)), ("Y", y(&at.y))]),
            Seg::Line(at) => ix_row(ix, Some("LineTo"), vec![("X", x(&at.x)), ("Y", y(&at.y))]),
            Seg::Arc { to, via } => ix_row(
                ix,
                Some("EllipticalArcTo"),
                vec![
                    ("X", x(&to.x)),
                    ("Y", y(&to.y)),
                    ("A", x(&via.x)),
                    ("B", y(&via.y)),
                    ("C", constant(0.0)),
                    // The ratio of the axes is 1 while the part keeps the shape of the design (a circle), and follows the box when it is stretched (an ellipse).
                    ("D", formula(format!("Width/Height*{}", number_text(shape_of_design(part))), 1.0, "")),
                ],
            ),
            Seg::Ellipse => ix_row(
                ix,
                Some("Ellipse"),
                vec![
                    ("X", x(&Co::fixed(0.5))),
                    ("Y", y(&Co::fixed(0.5))),
                    ("A", x(&Co::fixed(1.0))),
                    ("B", y(&Co::fixed(0.5))),
                    ("C", x(&Co::fixed(0.5))),
                    ("D", y(&Co::fixed(1.0))),
                ],
            ),
        };
        section.append_row(row);
    }
    section
}

/// The text of a tag: paper letters in the middle of the body, left of the tip.
fn text_block(sheet: &mut Sheet, share: f64, (w, h): (f64, f64)) {
    put(sheet, "TxtWidth", formula(format!("Width*{}", number_text(share)), w * share, "IN"));
    put(sheet, "TxtHeight", formula("Height*1".to_owned(), h, "IN"));
    put(sheet, "TxtPinX", formula(format!("Width*{}", number_text(share * 0.5)), w * share * 0.5, "IN"));
    put(sheet, "TxtPinY", formula("Height*0.5".to_owned(), h * 0.5, "IN"));
    put(sheet, "TxtLocPinX", formula("TxtWidth*0.5".to_owned(), w * share * 0.5, "IN"));
    put(sheet, "TxtLocPinY", formula("TxtHeight*0.5".to_owned(), h * 0.5, "IN"));
    put(sheet, "VerticalAlign", constant(1.0));
    for side in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"] {
        put(sheet, side, constant(0.0));
    }
    let size = Cell::constant(Value::from_text(&number_text(LETTERS / UNITS_PER_INCH))).with_unit("PT");
    let mut characters = Section::new("Character", None);
    characters.append_row(ix_row(0, None, vec![("Color", ink_cell(Ink::Paper)), ("Size", size)]));
    add_section(sheet, characters);
    let mut paragraphs = Section::new("Paragraph", None);
    paragraphs.append_row(ix_row(0, None, vec![("HorzAlign", constant(1.0))]));
    add_section(sheet, paragraphs);
}

/// Where a graphic stands: below the shape it shows, by formula, or at a place of its own.
pub(super) enum Stand {
    /// Below the middle of the foot of shape `host`, `gap` drawing units lower, now at `now`.
    Below {
        host: u32,
        gap: f64,
        now: (f64, f64),
    },
    At(f64, f64),
}

/// The formulas that stand a graphic below shape `host`: the middle of the foot of the host's box carried into the frame of the graphic's parent, so that a host that
/// moves, grows, turns or lies in a group takes the graphic with it.
pub(super) fn stand_formulas(host: u32, gap: f64) -> (String, String) {
    let foot = format!("LOCTOPAR(PNT(Sheet.{host}!Width*0.5,Sheet.{host}!Height*0),Sheet.{host}!Width,Width)");
    (format!("PNTX({foot})"), format!("PNTY({foot})-Height*0.5-{} in", number_text(gap)))
}

/// The group of a graphic: `members` in a box of `size` drawing units, standing as `stand` says, with the rows `user` in its `User` section.
pub(super) fn group(id: u32, members: Vec<Shape>, size: (f64, f64), stand: &Stand, user: Vec<Arc<Row>>) -> Shape {
    let mut shape = plain(id, ShapeType::Group);
    let sheet = Arc::make_mut(&mut shape.sheet);
    let (w, h) = size;
    match stand {
        Stand::Below { host, gap, now } => {
            let (x, y) = stand_formulas(*host, *gap);
            put(sheet, "PinX", formula(x, now.0, "IN"));
            put(sheet, "PinY", formula(y, now.1, "IN"));
        }
        Stand::At(x, y) => {
            put(sheet, "PinX", constant(*x).with_unit("IN"));
            put(sheet, "PinY", constant(*y).with_unit("IN"));
        }
    }
    put(sheet, "Width", constant(w).with_unit("IN"));
    put(sheet, "Height", constant(h).with_unit("IN"));
    put(sheet, "LocPinX", formula("Width*0.5".to_owned(), w * 0.5, "IN"));
    put(sheet, "LocPinY", formula("Height*0.5".to_owned(), h * 0.5, "IN"));
    put(sheet, "LockAspect", constant(1.0));
    add_section(sheet, user_section(user));
    shape.children = ShapeList::from_vec(members.into_iter().map(Arc::new).collect());
    shape
}
