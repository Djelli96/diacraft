//! The part of SVG the icon importer reads: one outline icon of a pinned set, as runs of lines and Bezier curves.
//!
//! **It is a closed subset, and everything else is refused** in words: an `svg` element drawn with a round stroke and no fill, and `path` elements that
//! hold nothing but their data. No other element, attribute, transform, style, clip, fill, `use`, text, DTD or processing instruction is read, because
//! none of them could be turned into geometry without saying something the file does not say. **One fill is read**: a `path` filled with
//! the stroke's own colour (`fill="currentColor"`) whose whole outline, control points included, fits in a square as wide as the stroke. Its round stroke
//! covers its inside, so the outline alone draws what the file draws (a dot), and it is read as an outline. Any other fill is refused. The path data is the SVG grammar (all the commands, with
//! implicit repeats); elliptical arcs become cubic Beziers, which a resize of any proportion carries exactly.
//!
//! The input is hostile: its size, its XML nodes, its runs and rows and the size of every number are capped before anything is built, and no input makes
//! the reader panic, loop or recurse.

/// The most bytes of one icon file.
pub const MAX_SVG_BYTES: usize = 16 * 1024;
/// The most XML nodes of one icon file.
const MAX_XML_NODES: u32 = 512;
/// The most runs (subpaths that draw something) of one icon: the engine's cap on the `Geometry` sections of a master.
pub const MAX_RUNS: usize = 64;
/// The most rows of one icon, a run's first point counted with its segments: the engine's cap on the rows of a master.
pub const MAX_ROWS: usize = 1_024;
/// The longest text of one number.
const MAX_NUMBER_BYTES: usize = 32;
/// The largest magnitude of a coordinate, a radius or a number of the view box, in the units of the view box.
const MAX_COORD: f64 = 10_000.0;
/// How far outside the view box a point or a control point may be, as a share of the side.
pub const MARGIN: f64 = 0.5;
/// Two points this close are one.
const SAME: f64 = 1.0e-9;

const SVG_NAMESPACE: &str = "http://www.w3.org/2000/svg";

/// A point. In an [`Outline`] it is a share of the view box: x to the right from its left edge, y **up** from its bottom edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pt {
    pub x: f64,
    pub y: f64,
}

impl Pt {
    fn new(x: f64, y: f64) -> Pt {
        Pt { x, y }
    }

    fn near(self, other: Pt) -> bool {
        (self.x - other.x).abs() <= SAME && (self.y - other.y).abs() <= SAME
    }

    /// The reflection of `self` in `centre`.
    fn mirrored(self, centre: Pt) -> Pt {
        Pt::new(2.0 * centre.x - self.x, 2.0 * centre.y - self.y)
    }
}

/// A piece of a run after the pen: its control points, then its end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Seg {
    Line(Pt),
    Quad(Pt, Pt),
    Cubic(Pt, Pt, Pt),
}

impl Seg {
    fn points(self) -> [Option<Pt>; 3] {
        match self {
            Seg::Line(p) => [Some(p), None, None],
            Seg::Quad(a, p) => [Some(a), Some(p), None],
            Seg::Cubic(a, b, p) => [Some(a), Some(b), Some(p)],
        }
    }
}

/// A subpath that draws something: where it starts and the pieces from there, at least one.
#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    pub start: Pt,
    pub segs: Vec<Seg>,
}

/// One icon, read.
#[derive(Clone, Debug, PartialEq)]
pub struct Outline {
    /// The view box's width and height, in its units.
    pub width: f64,
    pub height: f64,
    /// The width of the stroke, in the same units.
    pub stroke: f64,
    /// What the file's metadata comment says its category is, when it says one.
    pub category: Option<String>,
    /// The runs in the order of the file, their points as shares of the view box.
    pub runs: Vec<Run>,
}

/// The view box a file's `viewBox` gives.
#[derive(Clone, Copy)]
struct ViewBox {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

/// Reads one icon file. The error says in words what is wrong, with no path.
pub fn parse(bytes: &[u8]) -> Result<Outline, String> {
    if bytes.len() > MAX_SVG_BYTES {
        return Err(format!("the file is too large ({} bytes, at most {MAX_SVG_BYTES})", bytes.len()));
    }
    let text = std::str::from_utf8(bytes).map_err(|_| "the file is not UTF-8 XML".to_owned())?;
    let options = roxmltree::ParsingOptions { allow_dtd: false, nodes_limit: MAX_XML_NODES, ..roxmltree::ParsingOptions::default() };
    let xml = roxmltree::Document::parse_with_options(text, options).map_err(|e| format!("not XML the importer reads: {e}"))?;
    let mut category = None;
    for node in xml.descendants() {
        if node.is_pi() {
            return Err("a processing instruction is not read".to_owned());
        }
        if node.is_comment() && category.is_none() {
            category = node.text().and_then(category_of);
        }
    }
    let root = xml.root_element();
    if root.tag_name().name() != "svg" || root.tag_name().namespace() != Some(SVG_NAMESPACE) {
        return Err("the root element is not an SVG `svg` element".to_owned());
    }
    let (view, stroke) = root_attributes(root)?;
    let mut builder = Builder::default();
    for child in root.children() {
        if child.is_element() {
            path_element(child, &mut builder, stroke)?;
        } else if child.is_text() && child.text().is_some_and(|t| !t.trim().is_empty()) {
            return Err("text between the elements is not read".to_owned());
        }
    }
    let runs = builder.finish(view)?;
    Ok(Outline { width: view.width, height: view.height, stroke, category, runs })
}

/// The `category:` line of a metadata comment.
fn category_of(comment: &str) -> Option<String> {
    comment.lines().find_map(|line| {
        let line = line.trim();
        let (key, value) = line.split_once(':')?;
        key.trim().eq_ignore_ascii_case("category").then(|| value.trim().to_owned())
    })
}

/// The view box and the stroke width of the root element, whose attributes say an outline drawn with a round stroke and no fill.
fn root_attributes(root: roxmltree::Node<'_, '_>) -> Result<(ViewBox, f64), String> {
    let mut view = None;
    let mut stroke_width = None;
    let (mut fill, mut stroke, mut cap, mut join) = (None, None, None, None);
    for attribute in root.attributes() {
        if attribute.namespace().is_some() {
            return Err(format!("unsupported attribute `{}` on `svg`", clip(attribute.name())));
        }
        let value = attribute.value();
        match attribute.name() {
            "viewBox" => view = Some(view_box(value)?),
            "width" | "height" => {
                positive(value, attribute.name())?;
            }
            "stroke-width" => stroke_width = Some(positive(value, "stroke-width")?),
            "fill" => fill = Some(value),
            "stroke" => stroke = Some(value),
            "stroke-linecap" => cap = Some(value),
            "stroke-linejoin" => join = Some(value),
            other => return Err(format!("unsupported attribute `{}` on `svg`", clip(other))),
        }
    }
    for (name, got, want) in
        [("fill", fill, "none"), ("stroke", stroke, "currentColor"), ("stroke-linecap", cap, "round"), ("stroke-linejoin", join, "round")]
    {
        if got != Some(want) {
            return Err(format!("`{name}` must be `{want}`: the importer reads outline icons only"));
        }
    }
    let view = view.ok_or("`svg` has no `viewBox`")?;
    let stroke_width = stroke_width.ok_or("`svg` has no `stroke-width`")?;
    if stroke_width > view.width.min(view.height) {
        return Err("`stroke-width` is wider than the view box".to_owned());
    }
    Ok((view, stroke_width))
}

fn view_box(text: &str) -> Result<ViewBox, String> {
    let mut numbers = [0.0_f64; 4];
    let mut count = 0;
    for part in text.split([' ', '\t', '\r', '\n', ',']).filter(|p| !p.is_empty()) {
        let slot = numbers.get_mut(count).ok_or("`viewBox` has more than four numbers")?;
        *slot = decimal(part).ok_or("`viewBox` has a number the importer does not read")?;
        count += 1;
    }
    let [x, y, width, height] = numbers;
    if count != 4 || width <= 0.0 || height <= 0.0 {
        return Err("`viewBox` needs four numbers with a width and a height above 0".to_owned());
    }
    Ok(ViewBox { x, y, width, height })
}

/// A number above 0 in a plain attribute.
fn positive(text: &str, name: &str) -> Result<f64, String> {
    match decimal(text.trim()) {
        Some(n) if n > 0.0 => Ok(n),
        _ => Err(format!("`{name}` must be a number above 0")),
    }
}

/// A finite number of at most [`MAX_COORD`] written as the SVG grammar writes one (no `inf`, `nan` or hexadecimal).
fn decimal(text: &str) -> Option<f64> {
    if text.is_empty() || text.len() > MAX_NUMBER_BYTES || !text.bytes().all(|b| b.is_ascii_digit() || b"+-.eE".contains(&b)) {
        return None;
    }
    let n: f64 = text.parse().ok()?;
    (n.is_finite() && n.abs() <= MAX_COORD).then_some(n)
}

/// A name of the file as an error shows it: short, and with no control characters.
fn clip(name: &str) -> String {
    name.chars().filter(|c| !c.is_control()).take(40).collect()
}

/// Whether the whole of `data` is path data the reader reads, within the budgets of one icon. The export check asks it to tell a path's coordinates
/// from words.
pub fn is_path_data(data: &str) -> bool {
    data.len() <= MAX_SVG_BYTES && PathData::new(data).draw(&mut Builder::default()).is_ok()
}

/// The runs of one `d` attribute in the units of the file (y down), each with whether a close ended it, within the budgets of one path: the reader of
/// filled sets ([`super::filled`]) places them itself. A subpath that draws nothing is left out, as here.
pub(super) fn path_runs(data: &str) -> Result<Vec<(Run, bool)>, String> {
    let mut builder = Builder::default();
    PathData::new(data).draw(&mut builder)?;
    Ok(builder.runs.into_iter().zip(builder.closed).collect())
}

/// A finite number of at most [`MAX_COORD`], as the SVG grammar writes one: the reader of filled sets reads its attributes with it.
pub(super) fn plain_number(text: &str) -> Option<f64> {
    decimal(text)
}

/// Reads one child element of the root, which must be a `path` holding nothing but `d`, and a fill of the stroke's colour where the stroke covers the
/// fill (`stroke` is the stroke's width in the units of the view box).
fn path_element(node: roxmltree::Node<'_, '_>, builder: &mut Builder, stroke: f64) -> Result<(), String> {
    let tag = node.tag_name();
    if tag.name() != "path" || tag.namespace() != Some(SVG_NAMESPACE) {
        return Err(format!("unsupported element `{}`: only `path` is read", clip(tag.name())));
    }
    if node.children().any(|c| c.is_element() || (c.is_text() && c.text().is_some_and(|t| !t.trim().is_empty()))) {
        return Err("a `path` with content is not read".to_owned());
    }
    let mut data = None;
    let mut filled = false;
    for attribute in node.attributes() {
        let plain = attribute.namespace().is_none();
        if plain && attribute.name() == "fill" && attribute.value() == "currentColor" {
            filled = true;
            continue;
        }
        if !plain || attribute.name() != "d" {
            return Err(format!("unsupported attribute `{}` on `path`", clip(attribute.name())));
        }
        data = Some(attribute.value());
    }
    let first = builder.runs.len();
    PathData::new(data.ok_or("a `path` has no `d`")?).draw(builder)?;
    if filled && !covered(builder.runs.get(first..).unwrap_or_default(), stroke) {
        return Err("a filled `path` is read only when its stroke covers it: its outline fits in a square as wide as the stroke".to_owned());
    }
    Ok(())
}

/// Whether the box of `runs`, with every control point, is no wider and no taller than `stroke`: then a round stroke of that width along the outline
/// covers every point inside it, since no point inside a shape is farther from its outline than half the shorter side of its box.
fn covered(runs: &[Run], stroke: f64) -> bool {
    let points = runs.iter().flat_map(|run| std::iter::once(run.start).chain(run.segs.iter().flat_map(|seg| seg.points().into_iter().flatten())));
    let (mut low, mut high) = (Pt::new(f64::INFINITY, f64::INFINITY), Pt::new(f64::NEG_INFINITY, f64::NEG_INFINITY));
    for p in points {
        low = Pt::new(low.x.min(p.x), low.y.min(p.y));
        high = Pt::new(high.x.max(p.x), high.y.max(p.y));
    }
    !runs.is_empty() && high.x - low.x <= stroke && high.y - low.y <= stroke
}

/// The runs read so far, within the budgets, and whether a close ended each.
#[derive(Default)]
struct Builder {
    runs: Vec<Run>,
    closed: Vec<bool>,
    rows: usize,
}

impl Builder {
    /// Takes a finished run, when it draws something.
    fn push(&mut self, run: Run, closed: bool) -> Result<(), String> {
        if self.runs.len() >= MAX_RUNS {
            return Err(format!("too many runs: an icon holds at most {MAX_RUNS}"));
        }
        self.runs.push(run);
        self.closed.push(closed);
        Ok(())
    }

    /// Counts one more row.
    fn row(&mut self) -> Result<(), String> {
        self.rows += 1;
        if self.rows > MAX_ROWS {
            return Err(format!("too many rows: an icon holds at most {MAX_ROWS}"));
        }
        Ok(())
    }

    /// The runs as shares of the view box, y up; a point far outside it is refused.
    fn finish(self, view: ViewBox) -> Result<Vec<Run>, String> {
        if self.runs.is_empty() {
            return Err("there is no geometry to import".to_owned());
        }
        let share = |p: Pt| -> Result<Pt, String> {
            let shared = Pt::new((p.x - view.x) / view.width, 1.0 - (p.y - view.y) / view.height);
            let inside = |v: f64| v.is_finite() && (-MARGIN..=1.0 + MARGIN).contains(&v);
            if inside(shared.x) && inside(shared.y) { Ok(shared) } else { Err("a point is far outside the view box".to_owned()) }
        };
        self.runs
            .into_iter()
            .map(|run| {
                let segs = run
                    .segs
                    .into_iter()
                    .map(|seg| {
                        Ok(match seg {
                            Seg::Line(p) => Seg::Line(share(p)?),
                            Seg::Quad(a, p) => Seg::Quad(share(a)?, share(p)?),
                            Seg::Cubic(a, b, p) => Seg::Cubic(share(a)?, share(b)?, share(p)?),
                        })
                    })
                    .collect::<Result<Vec<_>, String>>()?;
                Ok(Run { start: share(run.start)?, segs })
            })
            .collect()
    }
}

/// Where the pen is while the data of one `path` is read.
struct Pen {
    at: Pt,
    /// Where the current subpath started.
    start: Pt,
    /// The run being drawn: `None` after a close or before the first segment of a subpath.
    run: Option<Run>,
    /// Whether a moveto has drawn nothing yet.
    fresh: bool,
    /// The last control point of the command before, for `S` and `T`: a cubic's or a quadratic's.
    cubic: Option<Pt>,
    quad: Option<Pt>,
}

impl Pen {
    /// Draws `seg` from the pen, starting a run when none is open.
    fn add(&mut self, seg: Seg, builder: &mut Builder) -> Result<(), String> {
        if seg.points().into_iter().flatten().any(|p| !(p.x.abs() <= MAX_COORD && p.y.abs() <= MAX_COORD)) {
            return Err("path data: a number out of range".to_owned());
        }
        if self.run.is_none() {
            builder.row()?;
            self.run = Some(Run { start: self.at, segs: Vec::new() });
        }
        builder.row()?;
        self.fresh = false;
        if let Some(run) = self.run.as_mut() {
            run.segs.push(seg);
        }
        if let Some(end) = seg.points().into_iter().flatten().last() {
            self.at = end;
        }
        Ok(())
    }

    /// Ends the run being drawn: closed when a `Z` ends it.
    fn end(&mut self, builder: &mut Builder, closed: bool) -> Result<(), String> {
        match self.run.take() {
            Some(run) => builder.push(run, closed),
            None => Ok(()),
        }
    }

    /// `Z`: back to the start of the subpath, with a line there when the pen is not there.
    fn close(&mut self, builder: &mut Builder) -> Result<(), String> {
        if self.run.is_none() {
            // A second `Z` is nothing. A subpath closed before it draws anything is a dot, which a round cap draws.
            if self.fresh {
                self.add(Seg::Line(self.at), builder)?;
                self.end(builder, true)?;
            }
            return Ok(());
        }
        if !self.at.near(self.start) {
            self.add(Seg::Line(self.start), builder)?;
        }
        self.end(builder, true)?;
        self.at = self.start;
        Ok(())
    }
}

/// The text of one `d` attribute, read a byte at a time.
struct PathData<'a> {
    bytes: &'a [u8],
    next: usize,
}

impl<'a> PathData<'a> {
    fn new(text: &'a str) -> PathData<'a> {
        PathData { bytes: text.as_bytes(), next: 0 }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.next).copied()
    }

    fn skip_space(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\r' | b'\n' | 0x0c)) {
            self.next += 1;
        }
    }

    /// Space and at most one comma. Whether there was a comma.
    fn separator(&mut self) -> bool {
        self.skip_space();
        let comma = self.peek() == Some(b',');
        if comma {
            self.next += 1;
            self.skip_space();
        }
        comma
    }

    fn at_number(&self) -> bool {
        matches!(self.peek(), Some(b'0'..=b'9' | b'.' | b'+' | b'-'))
    }

    fn digits(&mut self) -> usize {
        let from = self.next;
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.next += 1;
        }
        self.next - from
    }

    /// The next number, which must be there.
    fn number(&mut self) -> Result<f64, String> {
        let from = self.next;
        if matches!(self.peek(), Some(b'+' | b'-')) {
            self.next += 1;
        }
        let mut digits = self.digits();
        if self.peek() == Some(b'.') {
            self.next += 1;
            digits += self.digits();
        }
        if digits == 0 {
            return Err("path data: a number is missing".to_owned());
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.next += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.next += 1;
            }
            if self.digits() == 0 {
                return Err("path data: an exponent with no digits".to_owned());
            }
        }
        let text = self.bytes.get(from..self.next).and_then(|b| std::str::from_utf8(b).ok()).unwrap_or_default();
        decimal(text).ok_or_else(|| "path data: a number out of range".to_owned())
    }

    /// The next number after the separator that must come before it (a comma is optional).
    fn then_number(&mut self) -> Result<f64, String> {
        self.separator();
        self.number()
    }

    /// An arc flag: one `0` or `1`, which may touch what follows.
    fn flag(&mut self) -> Result<bool, String> {
        self.separator();
        let flag = match self.peek() {
            Some(b'0') => false,
            Some(b'1') => true,
            _ => return Err("path data: an arc flag must be 0 or 1".to_owned()),
        };
        self.next += 1;
        Ok(flag)
    }

    /// A point, relative to `from` when `relative`.
    fn point(&mut self, first: bool, relative: bool, from: Pt) -> Result<Pt, String> {
        let x = if first { self.number()? } else { self.then_number()? };
        let y = self.then_number()?;
        Ok(if relative { Pt::new(from.x + x, from.y + y) } else { Pt::new(x, y) })
    }

    /// Reads the whole data into runs.
    fn draw(mut self, builder: &mut Builder) -> Result<(), String> {
        let origin = Pt::new(0.0, 0.0);
        let mut pen = Pen { at: origin, start: origin, run: None, fresh: false, cubic: None, quad: None };
        let mut moved = false;
        loop {
            self.skip_space();
            let Some(command) = self.peek() else { break };
            if !command.is_ascii_alphabetic() {
                let found = if command == b',' { "a comma".to_owned() } else { format!("`{}`", clip(&char::from(command).to_string())) };
                return Err(format!("path data: a command is expected, found {found}"));
            }
            self.next += 1;
            if !moved && !matches!(command, b'M' | b'm') {
                return Err("path data must begin with a moveto".to_owned());
            }
            moved = true;
            if matches!(command, b'Z' | b'z') {
                pen.close(builder)?;
                (pen.cubic, pen.quad) = (None, None);
                continue;
            }
            if !matches!(command.to_ascii_uppercase(), b'M' | b'L' | b'H' | b'V' | b'C' | b'S' | b'Q' | b'T' | b'A') {
                return Err(format!("path data: unsupported command `{}`", char::from(command)));
            }
            self.skip_space();
            let mut command = command;
            loop {
                self.apply(command, &mut pen, builder)?;
                // Pairs after a moveto's first are lines of the same kind.
                command = match command {
                    b'M' => b'L',
                    b'm' => b'l',
                    other => other,
                };
                let comma = self.separator();
                if self.at_number() {
                    continue;
                }
                if comma {
                    return Err("path data: a comma with no number after it".to_owned());
                }
                break;
            }
        }
        pen.end(builder, false)
    }

    /// One command with one group of its numbers.
    fn apply(&mut self, command: u8, pen: &mut Pen, builder: &mut Builder) -> Result<(), String> {
        let relative = command.is_ascii_lowercase();
        let from = pen.at;
        let (mut cubic, mut quad) = (None, None);
        match command.to_ascii_uppercase() {
            b'M' => {
                let to = self.point(true, relative, from)?;
                if !(to.x.abs() <= MAX_COORD && to.y.abs() <= MAX_COORD) {
                    return Err("path data: a number out of range".to_owned());
                }
                pen.end(builder, false)?;
                (pen.at, pen.start, pen.fresh) = (to, to, true);
            }
            b'L' => {
                let to = self.point(true, relative, from)?;
                pen.add(Seg::Line(to), builder)?;
            }
            b'H' | b'V' => {
                let across = command.eq_ignore_ascii_case(&b'H');
                let n = self.number()?;
                let base = if across { from.x } else { from.y };
                let v = if relative { base + n } else { n };
                let to = if across { Pt::new(v, from.y) } else { Pt::new(from.x, v) };
                pen.add(Seg::Line(to), builder)?;
            }
            b'C' | b'S' => {
                let first = if command.eq_ignore_ascii_case(&b'C') {
                    let a = self.point(true, relative, from)?;
                    self.separator();
                    a
                } else {
                    pen.cubic.map_or(from, |c| c.mirrored(from))
                };
                let second = self.point(true, relative, from)?;
                let to = self.point(false, relative, from)?;
                pen.add(Seg::Cubic(first, second, to), builder)?;
                cubic = Some(second);
            }
            b'Q' | b'T' => {
                let control = if command.eq_ignore_ascii_case(&b'Q') {
                    let a = self.point(true, relative, from)?;
                    self.separator();
                    a
                } else {
                    pen.quad.map_or(from, |c| c.mirrored(from))
                };
                let to = self.point(true, relative, from)?;
                pen.add(Seg::Quad(control, to), builder)?;
                quad = Some(control);
            }
            b'A' => self.arc(relative, pen, builder)?,
            _ => return Err(format!("path data: unsupported command `{}`", char::from(command))),
        }
        (pen.cubic, pen.quad) = (cubic, quad);
        Ok(())
    }

    /// `A`: radii, the turn of the ellipse in degrees, two flags and the end. Drawn as cubic Beziers of at most a quarter turn each.
    fn arc(&mut self, relative: bool, pen: &mut Pen, builder: &mut Builder) -> Result<(), String> {
        let from = pen.at;
        let rx = self.number()?;
        let ry = self.then_number()?;
        let turn = self.then_number()?;
        let large = self.flag()?;
        let sweep = self.flag()?;
        let to = self.point(false, relative, from)?;
        if to.near(from) && (!large || to == from) {
            // SVG leaves out an arc that ends where it starts. A `large` arc that ends only within the tolerance still draws nearly a whole circle.
            return Ok(());
        }
        let (rx, ry) = (rx.abs(), ry.abs());
        if rx <= SAME || ry <= SAME {
            return pen.add(Seg::Line(to), builder);
        }
        for seg in arc_cubics(from, (rx, ry), turn, (large, sweep), to).ok_or("path data: an arc out of range")? {
            pen.add(seg, builder)?;
        }
        Ok(())
    }
}

/// The cubic Beziers of an SVG elliptical arc from `from` to `to`, two different points, with radii above 0 (the SVG specification's endpoint to
/// centre conversion, appendix B.2.4, with radii too small to reach scaled up). `None` when the arithmetic gives no finite curve.
fn arc_cubics(from: Pt, (rx, ry): (f64, f64), turn: f64, (large, sweep): (bool, bool), to: Pt) -> Option<Vec<Seg>> {
    let (sin, cos) = (turn % 360.0).to_radians().sin_cos();
    let (half_x, half_y) = ((from.x - to.x) / 2.0, (from.y - to.y) / 2.0);
    let (x1, y1) = (cos * half_x + sin * half_y, -sin * half_x + cos * half_y);
    let reach = (x1 / rx).powi(2) + (y1 / ry).powi(2);
    let grow = if reach > 1.0 { reach.sqrt() } else { 1.0 };
    let (rx, ry) = (rx * grow, ry * grow);
    let below = (rx * y1).powi(2) + (ry * x1).powi(2);
    if below.is_nan() || below <= 0.0 {
        return None;
    }
    let above = ((rx * ry).powi(2) - below).max(0.0);
    let side = if large == sweep { -1.0 } else { 1.0 };
    let factor = side * (above / below).sqrt();
    let (cx1, cy1) = (factor * rx * y1 / ry, -factor * ry * x1 / rx);
    let centre = Pt::new(cos * cx1 - sin * cy1 + (from.x + to.x) / 2.0, sin * cx1 + cos * cy1 + (from.y + to.y) / 2.0);
    let angle = |x: f64, y: f64| ((y - cy1) / ry).atan2((x - cx1) / rx);
    let start = angle(x1, y1);
    let mut delta = angle(-x1, -y1) - start;
    let full = std::f64::consts::TAU;
    if sweep && delta < 0.0 {
        delta += full;
    } else if !sweep && delta > 0.0 {
        delta -= full;
    }
    if !delta.is_finite() {
        return None;
    }
    let quarters = (delta.abs() / std::f64::consts::FRAC_PI_2 - 1.0e-6).ceil().clamp(1.0, 4.0);
    // `quarters` is 1, 2, 3 or 4.
    let count = quarters as u32;
    let step = delta / quarters;
    let handle = 4.0 / 3.0 * (step / 4.0).tan();
    let at = |a: f64| {
        let (s, c) = a.sin_cos();
        let point = Pt::new(centre.x + rx * c * cos - ry * s * sin, centre.y + rx * c * sin + ry * s * cos);
        let slope = Pt::new(-rx * s * cos - ry * c * sin, -rx * s * sin + ry * c * cos);
        (point, slope)
    };
    let mut segs = Vec::new();
    for i in 0..count {
        let a = start + step * f64::from(i);
        let (p, dp) = at(a);
        let (q, dq) = at(a + step);
        // The first piece starts at the pen and the last ends at the end the file gives.
        let p = if i == 0 { from } else { p };
        let end = if i + 1 == count { to } else { q };
        let first = Pt::new(p.x + handle * dp.x, p.y + handle * dp.y);
        let second = Pt::new(end.x - handle * dq.x, end.y - handle * dq.y);
        if ![first, second, end].iter().all(|v| v.x.is_finite() && v.y.is_finite()) {
            return None;
        }
        segs.push(Seg::Cubic(first, second, end));
    }
    Some(segs)
}
