//! Opens a bounded DOT graph as a new document with native shapes and glued connectors.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellName, Connects, Document, Row, RowKey, Section, Shape, ShapeType, Sheet, Text, TextPart, Value as CellValue};
use diacraft_dot::{Attributes, Graph};
use diacraft_layout::{Direction, Node as LayoutNode, Settings, Style};
use kurbo::Rect;

use crate::import::{Imported, Note};
use crate::stencil::{ensure_master_in, find_master, number_text};

mod path;

type Point = (f64, f64);
type Reply<T> = Result<T, String>;
const PAPER_MARGIN: f64 = 0.5;
const MAX_DRAWING: f64 = 40_000.0;

/// Whether the name can select the DOT reader when no drawing format claims it.
pub fn has_extension(name: &str) -> bool {
    Path::new(name).extension().and_then(|ext| ext.to_str()).is_some_and(|ext| ext.eq_ignore_ascii_case("dot") || ext.eq_ignore_ascii_case("gv"))
}

// Native, packaged OpenDocument and VSDX drawings share the ZIP local file header.
fn package(bytes: &[u8]) -> bool {
    bytes.starts_with(b"PK\x03\x04")
}

/// Other readers have already had first refusal. Leave ZIP packages to the VSDX reader.
pub(crate) fn matches(name: &str, bytes: &[u8]) -> bool {
    has_extension(name) && !package(bytes)
}

/// How much of a file with a DOT extension to inspect before reserving its full size.
pub fn probe_length(size: u64) -> usize {
    if size > diacraft_dot::MAX_INPUT as u64 { crate::draw::pictures::svg::HEAD_BYTES } else { 0 }
}

/// The byte cap for a file with a DOT extension, given its bounded prefix.
/// A package or a flat OpenDocument drawing keeps the ordinary drawing cap.
pub fn file_limit(head: &[u8]) -> Option<u64> {
    use crate::draw::pictures::svg;
    if package(head) || (diacraft_odg::Form::of(head) == diacraft_odg::Form::Flat && diacraft_odg::sniff(head).is_some()) {
        return None;
    }
    // A scene's type may follow its elements, beyond the prefix. A JSON object
    // cannot begin a DOT graph, so allow the scene reader to inspect it first.
    let text = head.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(head);
    if text.iter().find(|byte| !byte.is_ascii_whitespace()) == Some(&b'{') {
        return Some(diacraft_scenejson::Limits::default().max_file_bytes as u64);
    }
    match diacraft_mxfile::sniff(head) {
        Some(diacraft_mxfile::Kind::Svg) if plain_svg(head) => Some(svg::MAX_SVG_PICTURE_BYTES),
        Some(_) => Some(diacraft_mxfile::limits::MAX_FILE_BYTES),
        None if svg::is_gzip(head) || diacraft_doc::standin::is_svg(head) => Some(svg::MAX_SVG_PICTURE_BYTES),
        None => Some(diacraft_dot::MAX_INPUT as u64),
    }
}

// An SVG may carry a draw.io diagram. Until the complete start tag rules
// that out, give the diagram reader its usual first look at the file.
fn plain_svg(head: &[u8]) -> bool {
    use diacraft_container::xml::{PullLimits, XmlText};
    let limits = PullLimits { xml: Default::default(), max_document_nodes: 1024 };
    let Ok(text) = XmlText::new(head) else { return false };
    text.pull(&limits, Default::default()).is_ok_and(|(_, root)| root.attr("content").is_none())
}

/// Read a DOT input for a headless export. Other file types pass through.
pub fn read_unattended(bytes: &[u8], name: &str) -> Reply<Option<(Document, Imported)>> {
    if !matches(name, bytes) {
        return Ok(None);
    }
    let reservation = crate::memory::reserve_read();
    read(bytes, name, reservation.bytes()).map(Some)
}

pub(crate) fn read(bytes: &[u8], name: &str, room: u64) -> Reply<(Document, Imported)> {
    // Keep room for the finished model alongside the parser, including two glue rows, connection points, and
    // drawing/style cells per edge. Each authored spline point also generates local geometry.
    let room = usize::try_from(room).unwrap_or(usize::MAX);
    let graph = diacraft_dot::read(bytes, room / 2).map_err(|why| why.to_string())?;
    let node_budget = graph.nodes.len().saturating_mul(16_384);
    let edge_budget = graph.edges.len().saturating_mul(24_576);
    let authored_points = graph.edges.iter().map(|edge| path::point_count(attr(&edge.attributes, "pos"))).fold(0_usize, usize::saturating_add);
    // Charge defaults at every edge that inherits them, not once for the file text.
    let geometry_budget = authored_points.saturating_mul(2_048);
    if node_budget.saturating_add(edge_budget).saturating_add(geometry_budget) > room / 2 {
        return Err("the DOT drawing exceeds the available memory budget".to_owned());
    }
    let mut notes = Warnings::default();
    notes.count("dot_clusters", graph.clusters);
    notes.count("dot_ports", graph.ports);
    notes.unknown_keys(&graph.attributes, &["bb", "rankdir"]);
    let nodes = positions(&graph, &mut notes)?;
    let routes = path::routes(&graph, &nodes, &mut notes)?;
    let origin = bounds(&graph, &nodes, &routes)?;
    let mut doc = Document::new_blank();
    let file = Path::new(name).file_name().and_then(|name| name.to_str()).unwrap_or_default();
    let stem = Path::new(file).file_stem().and_then(|part| part.to_str()).unwrap_or_default();
    if !stem.is_empty() {
        doc.title = Arc::from(crate::shown(stem, 128));
    }
    let mut shapes = make_nodes(&mut doc, &graph, &nodes, origin.offset, &mut notes)?;
    let mut connectors = Vec::with_capacity(graph.edges.len());
    let mut rows = Vec::with_capacity(graph.edges.len().saturating_mul(2));
    for (index, (edge, route)) in graph.edges.iter().zip(routes).enumerate() {
        notes.unknown_keys(
            &edge.attributes,
            &["pos", "label", "color", "style", "dir", "arrowhead", "arrowtail", "fontcolor", "fontsize", "penwidth"],
        );
        let id = local_id(graph.nodes.len().saturating_add(index))?;
        let (from, to) = (offset_by(route.from, origin.offset), offset_by(route.to, origin.offset));
        let begin = connection(&mut shapes, edge.from, from, &nodes, origin.offset)?;
        let end = connection(&mut shapes, edge.to, to, &nodes, origin.offset)?;
        let (mut connector, glue) = crate::draw::imported_connector(id, begin, end);
        let sheet = Arc::make_mut(&mut connector.sheet);
        let (begins, ends) = arrows(&edge.attributes, graph.directed);
        cell(sheet, "BeginArrow", CellValue::from_text(&begins.to_string()));
        cell(sheet, "EndArrow", CellValue::from_text(&ends.to_string()));
        appearance(sheet, &edge.attributes, false, false, &mut notes)?;
        if let Some(label) = edge.attributes.get("label") {
            connector.text = Some(text(label, ""));
        }
        path::draw(&mut connector, route);
        rows.extend(glue);
        connectors.push(Arc::new(connector));
    }
    let page = doc.pages.get_mut(0).ok_or("the DOT drawing has no page")?;
    let page = Arc::make_mut(page);
    let sheet = Arc::make_mut(&mut page.sheet);
    length(sheet, "PageWidth", origin.size.0);
    length(sheet, "PageHeight", origin.size.1);
    for shape in shapes {
        page.push_shape(Arc::new(shape));
    }
    for connector in connectors {
        page.push_shape(connector);
    }
    page.connects = Connects::from_vec(rows);
    let imported = Imported { name: crate::shown(file, 160), notes: notes.finish(), routed: 0, left_unrouted: 0 };
    Ok((doc, imported))
}

#[derive(Default)]
struct Warnings(BTreeMap<&'static str, usize>);

impl Warnings {
    fn count(&mut self, kind: &'static str, count: usize) {
        if count != 0 {
            let total = self.0.entry(kind).or_default();
            *total = total.saturating_add(count);
        }
    }

    fn add(&mut self, kind: &'static str) {
        self.count(kind, 1);
    }

    fn unknown_keys(&mut self, attrs: &Attributes, keys: &[&str]) {
        self.count("dot_attributes", attrs.keys().filter(|name| !keys.contains(&name.as_str())).count());
    }

    fn finish(self) -> Vec<Note> {
        self.0
            .into_iter()
            .map(|(class, count)| Note { class: class.to_owned(), count: count as u64, cases: Vec::new(), libraries: Vec::new() })
            .collect()
    }
}

fn attr<'a>(attributes: &'a Attributes, key: &str) -> &'a str {
    attributes.get(key).map_or("", String::as_str)
}

fn local_id(index: usize) -> Reply<u32> {
    u32::try_from(index.saturating_add(1)).map_err(|_| "the DOT drawing has too many shapes".to_owned())
}

fn number(text: &str) -> Option<f64> {
    text.trim().parse::<f64>().ok().filter(|n| n.is_finite() && n.abs() <= MAX_DRAWING * 72.0)
}

fn points(text: &str) -> Option<Point> {
    let (x, y) = text.trim().trim_end_matches('!').split_once(',')?;
    Some((number(x)? / 72.0, number(y)? / 72.0))
}

fn dimension(text: &str, default: f64) -> f64 {
    // Both the size and its half (the local pin) must survive number_text's nine decimal places.
    number(text).filter(|n| *n > 0.0 && *n <= MAX_DRAWING).unwrap_or(default).max(2.0e-9)
}

fn node_box(node: &LayoutNode) -> Rect {
    Rect::from_center_size((node.x, node.y), (node.width, node.height))
}

fn positions(graph: &Graph, notes: &mut Warnings) -> Reply<Vec<LayoutNode>> {
    let pinned: Vec<_> = graph.nodes.iter().map(|node| points(attr(&node.attributes, "pos"))).collect();
    let reference = pinned.iter().flatten().next().copied().unwrap_or_default();
    let mut layout = diacraft_layout::Graph::default();
    for (node, &at) in graph.nodes.iter().zip(&pinned) {
        let attributes = &node.attributes;
        let width = dimension(attr(attributes, "width"), 0.75);
        let height = dimension(attr(attributes, "height"), 0.5);
        let (width, height) =
            if attr(attributes, "shape").eq_ignore_ascii_case("circle") { (width.max(height), width.max(height)) } else { (width, height) };
        if at.is_none() && attributes.contains_key("pos") {
            notes.add("dot_positions");
        }
        let (x, y) = at.unwrap_or(reference);
        layout.nodes.push(LayoutNode { width, height, x, y });
    }
    if pinned.iter().any(Option::is_none) {
        layout.edges = graph.edges.iter().map(|edge| (edge.from as u32, edge.to as u32)).collect();
        let direction = match attr(&graph.attributes, "rankdir") {
            "LR" => Direction::LeftToRight,
            "RL" => Direction::RightToLeft,
            "BT" => Direction::BottomToTop,
            _ => Direction::TopToBottom,
        };
        let settings = Settings { style: Style::Flowchart(direction), gap_x: 0.45, gap_y: 0.65 };
        let places = diacraft_layout::layout(&layout, &settings).map_err(|why| why.to_string())?;
        // Align the first pin with its authored position before restoring the others. This
        // preserves the flow even when the pinned node is the target of an edge.
        let offset = pinned.iter().zip(&places).find_map(|(pin, &(x, y))| pin.map(|(px, py)| (px - x, py - y))).unwrap_or_default();
        for ((node, given), placed) in layout.nodes.iter_mut().zip(&pinned).zip(places) {
            (node.x, node.y) = given.unwrap_or_else(|| offset_by(placed, offset));
        }
        // Keep the relative positions from the layout. Separating the two groups as boxes
        // visits each node only a few times, even for thousands of pins at the same place.
        let extent =
            |fixed| layout.nodes.iter().zip(&pinned).filter(|(_, pin)| pin.is_some() == fixed).map(|(n, _)| node_box(n)).reduce(|a, b| a.union(b));
        if let (Some(fixed), Some(free)) = (extent(true), extent(false))
            && fixed.overlaps(free)
        {
            let shift = match direction {
                Direction::LeftToRight => (fixed.x1 + settings.gap_x - free.x0, 0.0),
                Direction::RightToLeft => (fixed.x0 - settings.gap_x - free.x1, 0.0),
                Direction::BottomToTop => (0.0, fixed.y1 + settings.gap_y - free.y0),
                Direction::TopToBottom => (0.0, fixed.y0 - settings.gap_y - free.y1),
            };
            for (node, pin) in layout.nodes.iter_mut().zip(pinned) {
                if pin.is_none() {
                    (node.x, node.y) = offset_by((node.x, node.y), shift);
                }
            }
        }
    }
    Ok(layout.nodes)
}

struct Bounds {
    offset: Point,
    size: Point,
}

fn bounds(graph: &Graph, nodes: &[LayoutNode], routes: &[path::Route]) -> Reply<Bounds> {
    let mut bb = attr(&graph.attributes, "bb").split(',').map(number);
    let authored = match (bb.next(), bb.next(), bb.next(), bb.next()) {
        (Some(Some(x)), Some(Some(y)), Some(Some(w)), Some(Some(h))) => Some(Rect::from_points((x / 72.0, y / 72.0), (w / 72.0, h / 72.0))),
        _ => None,
    };
    let area =
        nodes.iter().map(node_box).chain(routes.iter().map(path::Route::bounds)).chain(authored).reduce(|a, b| a.union(b)).unwrap_or(Rect::ZERO);
    let width = area.width() + 2.0 * PAPER_MARGIN;
    let height = area.height() + 2.0 * PAPER_MARGIN;
    if width > MAX_DRAWING || height > MAX_DRAWING {
        return Err("the DOT layout is too large to put on a DiaCraft page".to_owned());
    }
    Ok(Bounds { offset: (PAPER_MARGIN - area.x0, PAPER_MARGIN - area.y0), size: (width, height) })
}

fn make_nodes(doc: &mut Document, graph: &Graph, nodes: &[LayoutNode], offset: Point, notes: &mut Warnings) -> Reply<Vec<Shape>> {
    let mut masters = BTreeMap::new();
    let mut shapes = Vec::with_capacity(nodes.len());
    for (index, (node, place)) in graph.nodes.iter().zip(nodes).enumerate() {
        notes.unknown_keys(
            &node.attributes,
            &["pos", "width", "height", "shape", "label", "style", "color", "fillcolor", "fontcolor", "fontsize", "penwidth"],
        );
        let mut shape = Shape::new(local_id(index)?);
        shape.kind = ShapeType::Shape;
        let kind = attr(&node.attributes, "shape").to_ascii_lowercase();
        let master_name = match kind.as_str() {
            "" | "ellipse" | "oval" | "circle" => "ellipse",
            "diamond" => "diamond",
            "box" | "rect" | "rectangle" | "record" | "mrecord" | "none" | "plaintext" | "plain" => "rectangle",
            _ => {
                notes.add("dot_shapes");
                "rectangle"
            }
        };
        let master = if let Some(master) = masters.get(master_name) {
            *master
        } else {
            let spec = find_master(master_name).ok_or("a built-in DOT shape is unavailable")?;
            let master = ensure_master_in(doc, spec, crate::template::system_units()).map_err(|why| why.to_string())?;
            masters.insert(master_name, master);
            master
        };
        shape.master = Some(master);
        let name: Arc<str> = Arc::from(node.name.as_str());
        shape.name = Some(Arc::clone(&name));
        shape.text = Some(if let Some(label) = node.attributes.get("label") {
            let flattened = matches!(kind.as_str(), "record" | "mrecord").then(|| record(label));
            text(flattened.as_deref().unwrap_or(label), &node.name)
        } else {
            literal(name)
        });
        let sheet = Arc::make_mut(&mut shape.sheet);
        let (x, y) = offset_by((place.x, place.y), offset);
        for (name, value) in [("PinX", x), ("PinY", y), ("Width", place.width), ("Height", place.height)] {
            length(sheet, name, value);
        }
        insert(sheet, "LocPinX", Cell::with_formula("Width*0.5", Some(CellValue::from_text(&number_text(place.width / 2.0)))).with_unit("IN"));
        insert(sheet, "LocPinY", Cell::with_formula("Height*0.5", Some(CellValue::from_text(&number_text(place.height / 2.0)))).with_unit("IN"));
        cell(sheet, "ObjType", CellValue::from_text("1"));
        appearance(sheet, &node.attributes, true, matches!(kind.as_str(), "none" | "plaintext" | "plain"), notes)?;
        shapes.push(shape);
    }
    Ok(shapes)
}

fn anchors(nodes: &[LayoutNode], from: usize, to: usize) -> Reply<(Point, Point, path::Sides)> {
    let begin = nodes.get(from).ok_or("a DOT edge has no source node")?;
    let end = nodes.get(to).ok_or("a DOT edge has no target node")?;
    if from == to {
        return Ok(((begin.x + begin.width / 2.0, begin.y), (begin.x, begin.y + begin.height / 2.0), path::Sides::RightTop));
    }
    let dx = end.x - begin.x;
    let dy = end.y - begin.y;
    let horizontal = dx.abs() >= dy.abs();
    Ok(if horizontal {
        ((begin.x + begin.width * 0.5 * dx.signum(), begin.y), (end.x - end.width * 0.5 * dx.signum(), end.y), path::Sides::LeftRight)
    } else {
        ((begin.x, begin.y + begin.height * 0.5 * dy.signum()), (end.x, end.y - end.height * 0.5 * dy.signum()), path::Sides::TopBottom)
    })
}

fn connection(shapes: &mut [Shape], node: usize, at: Point, nodes: &[LayoutNode], offset: Point) -> Reply<(u32, u32, Point)> {
    let shape = shapes.get_mut(node).ok_or("a DOT edge names no shape")?;
    let n = nodes.get(node).ok_or("a DOT edge names no node")?;
    let local = (at.0 - (n.x + offset.0) + n.width * 0.5, at.1 - (n.y + offset.1) + n.height * 0.5);
    let sheet = Arc::make_mut(&mut shape.sheet);
    let section_at = sheet.sections.iter().position(|section| section.name.as_str() == "Connection");
    let section_at = match section_at {
        Some(index) => index,
        None => {
            let index = sheet.sections.len();
            sheet.sections.push(Arc::new(Section::new("Connection", None)));
            index
        }
    };
    let section = Arc::make_mut(sheet.sections.get_mut(section_at).ok_or("a DOT shape is missing its connection section")?);
    // The basic masters define only their perimeter points near the bottom of the index range.
    let ix = local_id(section.rows.len())?.saturating_add(31);
    let mut row = Row { ix: Some(ix), ..Row::default() };
    for (name, cell) in [
        ("X", Cell::with_formula(&format!("Width*{}", number_text(local.0 / n.width)), Some(CellValue::from_text(&number_text(local.0))))),
        ("Y", Cell::with_formula(&format!("Height*{}", number_text(local.1 / n.height)), Some(CellValue::from_text(&number_text(local.1))))),
        ("DirX", Cell::constant(CellValue::from_text("0"))),
        ("DirY", Cell::constant(CellValue::from_text("0"))),
        ("Type", Cell::constant(CellValue::from_text("0"))),
    ] {
        row.cells.insert(CellName::new(name), cell);
    }
    section.rows.push(Arc::new(row));
    Ok((shape.id, ix, at))
}

fn arrows(attributes: &Attributes, directed: bool) -> (u32, u32) {
    let head = arrow(attr(attributes, "arrowhead"));
    let tail = arrow(attr(attributes, "arrowtail"));
    match attr(attributes, "dir") {
        "both" => (tail, head),
        "back" => (tail, 0),
        "forward" => (0, head),
        "none" => (0, 0),
        _ if directed => (0, head),
        _ => (0, 0),
    }
}

fn arrow(value: &str) -> u32 {
    match value {
        "none" => 0,
        "open" | "vee" | "halfopen" => 1,
        "diamond" | "odiamond" => 13,
        _ => 4,
    }
}

fn appearance(sheet: &mut Sheet, attrs: &Attributes, node: bool, no_outline: bool, notes: &mut Warnings) -> Reply<()> {
    let mut line = if no_outline { "0" } else { "1" };
    let mut fill = false;
    let mut bold = false;
    for style in attr(attrs, "style").split(',').map(str::trim) {
        match style {
            "filled" if node => fill = true,
            "dashed" => line = "2",
            "dotted" => line = "3",
            "solid" if !no_outline => line = "1",
            "bold" => bold = true,
            "rounded" if node => length(sheet, "Rounding", 0.10),
            "" => {}
            _ => notes.add("dot_styles"),
        }
    }
    cell(sheet, "LinePattern", CellValue::from_text(if no_outline { "0" } else { line }));
    cell(sheet, "FillPattern", CellValue::from_text(if fill && !no_outline { "1" } else { "0" }));
    for (key, name) in [("color", "LineColor"), ("fillcolor", "FillForegnd")] {
        if let Some(value) = attrs.get(key) {
            if let Some(color) = color(value) {
                cell(sheet, name, CellValue::from_text(&color));
            } else {
                notes.add("dot_colors");
            }
        }
    }
    if let Some(weight) = number(attr(attrs, "penwidth")).filter(|n| *n > 0.0) {
        length(sheet, "LineWeight", weight / 72.0);
    } else if bold {
        length(sheet, "LineWeight", 2.0 / 72.0);
    }
    if let Some(size) = number(attr(attrs, "fontsize")).filter(|n| *n > 0.0) {
        sheet
            .set_cell(
                &CellAddr::in_row("Character", None, RowKey::Ix(0), "Size"),
                Cell::constant(CellValue::from_text(&number_text(size / 72.0))).with_unit("IN"),
            )
            .map_err(|why| why.to_string())?;
    }
    if let Some(value) = attrs.get("fontcolor") {
        if let Some(color) = color(value) {
            sheet
                .set_cell(&CellAddr::in_row("Character", None, RowKey::Ix(0), "Color"), Cell::constant(CellValue::from_text(&color)))
                .map_err(|why| why.to_string())?;
        } else {
            notes.add("dot_colors");
        }
    }
    Ok(())
}

fn color(value: &str) -> Option<String> {
    if value.len() == 7 && value.strip_prefix('#').is_some_and(|digits| digits.bytes().all(|b| b.is_ascii_hexdigit())) {
        return Some(value.to_owned());
    }
    let hex = match value.to_ascii_lowercase().as_str() {
        "black" => "#000000",
        "white" => "#ffffff",
        "red" => "#ff0000",
        "green" => "#00ff00",
        "blue" => "#0000ff",
        "yellow" => "#ffff00",
        "gray" | "grey" => "#808080",
        "lightgray" | "lightgrey" => "#d3d3d3",
        "orange" => "#ffa500",
        "purple" => "#a020f0",
        "cyan" => "#00ffff",
        "magenta" => "#ff00ff",
        _ => return None,
    };
    Some(hex.to_owned())
}

fn record(value: &str) -> String {
    let mut out = String::new();
    let mut port = false;
    for c in value.chars() {
        match c {
            '<' => port = true,
            '>' if port => port = false,
            _ if port => {}
            '{' | '}' => {}
            '|' => out.push('\n'),
            _ => out.push(c),
        }
    }
    out
}

fn text(value: &str, name: &str) -> Arc<Text> {
    const MAX_LABEL: usize = 8_192;
    let mut label = String::new();
    let mut chars = value.chars().peekable();
    while let Some(c) = chars.next() {
        let next = if c == '\\' { chars.peek().copied() } else { None };
        match next {
            Some('\\') => {
                chars.next();
                label.push('\\');
            }
            Some('N') => {
                chars.next();
                let available = MAX_LABEL.saturating_sub(label.len());
                label.push_str(name.get(..name.floor_char_boundary(available.min(name.len()))).unwrap_or_default());
            }
            Some('n' | 'r' | 'l') => {
                chars.next();
                label.push('\n');
            }
            _ => label.push(c),
        }
        if label.len() >= MAX_LABEL {
            label.truncate(label.floor_char_boundary(MAX_LABEL));
            break;
        }
    }
    literal(Arc::from(label))
}

fn literal(label: Arc<str>) -> Arc<Text> {
    Arc::new(Text { parts: vec![TextPart::Chars(label)], ..Text::default() })
}

fn offset_by(point: Point, offset: Point) -> Point {
    (point.0 + offset.0, point.1 + offset.1)
}

fn insert(sheet: &mut Sheet, name: &str, cell: Cell) {
    sheet.cells.insert(CellName::new(name), cell);
}

fn cell(sheet: &mut Sheet, name: &str, value: CellValue) {
    insert(sheet, name, Cell::constant(value));
}

fn length(sheet: &mut Sheet, name: &str, value: f64) {
    insert(sheet, name, Cell::constant(CellValue::from_text(&number_text(value))).with_unit("IN"));
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn only_a_large_dot_name_needs_a_prefix_and_the_content_selects_its_limit() {
        let dot = diacraft_dot::MAX_INPUT as u64;
        let svg = crate::draw::pictures::svg::MAX_SVG_PICTURE_BYTES;
        let diagram = diacraft_mxfile::limits::MAX_FILE_BYTES;
        assert_eq!(probe_length(dot), 0);
        assert!((1..=64 * 1024).contains(&probe_length(dot + 1)));
        assert_eq!(file_limit(b"digraph { a -> b }"), Some(dot));
        assert_eq!(file_limit(b"\xEF\xBB\xBF\n {"), Some(diacraft_scenejson::Limits::default().max_file_bytes as u64));
        assert_eq!(file_limit(b"PK\x03\x04"), None);
        assert_eq!(file_limit(b"\x1f\x8b"), Some(svg));
        assert_eq!(file_limit(br#"<svg width="20" height="20">"#), Some(svg));
        assert_eq!(file_limit(br#"<svg content="a diagram">"#), Some(diagram));
        assert_eq!(file_limit(br#"<svg width="20" content=""#), Some(diagram));
        assert_eq!(file_limit(b"<mxfile>"), Some(diagram));
    }

    #[test]
    fn inherited_spline_geometry_is_charged_at_every_edge() {
        let positions = " 1,1 2,2 3,3".repeat(90);
        let edges = (1..=7).map(|i| format!("n0 -> n{i};")).collect::<String>();
        let input = format!("digraph {{ edge [pos=\"0,0{positions}\"] {edges} }}");
        let error = read(input.as_bytes(), "inherited.gv", 1_048_576).unwrap_err();
        assert_eq!(error, "the DOT drawing exceeds the available memory budget");
    }

    #[test]
    fn a_spline_separator_always_starts_a_new_point() {
        for separator in [";", "; ", " ; "] {
            let input = format!(r#"digraph {{ a -> b [pos="0,0 1,1 2,2 3,3{separator}4,4 5,5 6,6 7,7"] }}"#);
            let error = read(input.as_bytes(), "curves.gv", 143_360).unwrap_err();
            assert_eq!(error, "the DOT drawing exceeds the available memory budget");
            read(input.as_bytes(), "curves.gv", 147_456).unwrap();
        }
    }

    #[test]
    fn a_page_contains_the_actual_extents_even_far_from_zero() {
        let page_width = |source: &[u8]| {
            let (doc, _) = read(source, "placed.gv", 1_048_576).unwrap();
            doc.page(1).unwrap().sheet.cell("PageWidth").unwrap().value.as_ref().unwrap().number().unwrap()
        };
        assert_eq!(page_width(b"graph {}"), 1.0);
        assert_eq!(page_width(br#"graph { a [pos="2879999,0"] }"#), 1.75);
        let wide = br#"graph { a [pos="-2879999,0"] b [pos="2879999,0"] }"#;
        assert_eq!(read(wide, "wide.gv", 1_048_576).unwrap_err(), "the DOT layout is too large to put on a DiaCraft page");
    }

    #[test]
    fn a_pinned_target_keeps_the_flow_and_page_size_when_translated() {
        for rank in ["TB", "BT", "LR", "RL"] {
            let size = |position| {
                let source = format!(r#"digraph {{ rankdir={rank}; a -> b; b [pos="{position},0"] }}"#);
                let graph = diacraft_dot::read(source.as_bytes(), 1_048_576).unwrap();
                let mut notes = Warnings::default();
                let nodes = positions(&graph, &mut notes).unwrap();
                let routes = path::routes(&graph, &nodes, &mut notes).unwrap();
                let page = bounds(&graph, &nodes, &routes).unwrap();
                let (a, b) = (nodes[0], nodes[1]);
                match rank {
                    "TB" => assert!(a.y > b.y),
                    "BT" => assert!(a.y < b.y),
                    "LR" => assert!(a.x < b.x),
                    _ => assert!(a.x > b.x),
                }
                page.size
            };
            let far = size(2_879_999);
            let near = size(0);
            assert!((far.0 - near.0).abs() < 1e-8 && (far.1 - near.1).abs() < 1e-8);
        }
    }

    #[test]
    fn automatic_positions_do_not_cover_pinned_boxes() {
        let graph = diacraft_dot::read(br#"digraph { a; b [pos="0,0"]; c [pos="144,-72",width=2]; d }"#, 1_048_576).unwrap();
        let places = positions(&graph, &mut Warnings::default()).unwrap();
        assert_eq!((places[1].x, places[1].y), (0.0, 0.0));
        assert_eq!((places[2].x, places[2].y), (2.0, -1.0));
        for free in [&places[0], &places[3]] {
            for fixed in [&places[1], &places[2]] {
                assert!(
                    (free.x - fixed.x).abs() >= (free.width + fixed.width) / 2.0 || (free.y - fixed.y).abs() >= (free.height + fixed.height) / 2.0
                );
            }
        }
    }
}
