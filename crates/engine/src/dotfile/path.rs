//! DOT layout points are in points with y upward. Convert each cubic to one
//! absolute, clamped NURBS row in the connector's frame.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::draw::route::{Dir, STANDOFF, route};
use crate::stencil::number_text;
use diacraft_doc::{Cell, CellName, Row, Rows, Shape, Value};
use diacraft_dot::Graph;
use kurbo::Rect;

use super::{LayoutNode, Point, Reply, Warnings, anchors, attr, cell, insert, length, points};

struct Spline {
    start: Option<Point>,
    end: Option<Point>,
    points: Vec<Point>,
}

pub(super) enum Sides {
    LeftRight,
    TopBottom,
    RightTop,
}

fn subpaths(value: &str) -> impl Iterator<Item = std::str::SplitWhitespace<'_>> {
    value.split(';').map(str::split_whitespace)
}

pub(super) fn point_count(value: &str) -> usize {
    subpaths(value).flatten().count()
}

fn splines(value: &str) -> Option<Vec<Spline>> {
    if value.is_empty() {
        return None;
    }
    let mut list = Vec::new();
    for subpath in subpaths(value) {
        let mut path = Spline { start: None, end: None, points: Vec::new() };
        for word in subpath {
            if let Some(pair) = word.strip_prefix("s,") {
                path.start = Some(points(pair)?);
            } else if let Some(pair) = word.strip_prefix("e,") {
                path.end = Some(points(pair)?);
            } else {
                path.points.push(points(word)?);
            }
        }
        if path.points.len() < 4 || !(path.points.len() - 1).is_multiple_of(3) {
            return None;
        }
        list.push(path);
    }
    Some(list)
}

enum Geometry {
    Authored(Vec<Spline>),
    Automatic { points: Vec<Point>, label: Option<Point> },
}

/// Keep coordinates in the graph's frame until the page contains every bend.
pub(super) struct Route {
    pub(super) from: Point,
    pub(super) to: Point,
    geometry: Geometry,
}

impl Route {
    pub(super) fn bounds(&self) -> Rect {
        let mut area = Rect::from_points(self.from, self.to);
        match &self.geometry {
            Geometry::Authored(paths) => {
                for path in paths {
                    for point in path.start.iter().chain(&path.end).chain(&path.points) {
                        area = area.union_pt(*point);
                    }
                }
            }
            Geometry::Automatic { points, .. } => {
                for point in points {
                    area = area.union_pt(*point);
                }
            }
        }
        area
    }
}

pub(super) fn routes(graph: &Graph, nodes: &[LayoutNode], notes: &mut Warnings) -> Reply<Vec<Route>> {
    let mut groups = BTreeMap::new();
    let mut routes = Vec::with_capacity(graph.edges.len());
    for edge in &graph.edges {
        if let Some(paths) = splines(attr(&edge.attributes, "pos"))
            && let Some(from) = paths.first().and_then(|p| p.start.or_else(|| p.points.first().copied()))
            && let Some(to) = paths.last().and_then(|p| p.end.or_else(|| p.points.last().copied()))
        {
            routes.push(Route { from, to, geometry: Geometry::Authored(paths) });
            continue;
        }
        if edge.attributes.contains_key("pos") {
            notes.add("dot_routes");
        }
        let (from, to, sides) = anchors(nodes, edge.from, edge.to)?;
        // Edges in either direction share the same space. Keep the first route and
        // place subsequent ones alternately on either side, in source order.
        let key = (edge.from.min(edge.to), edge.from.max(edge.to));
        let index = groups.entry(key).or_insert(0_u32);
        let geometry = automatic(from, to, sides, *index);
        *index = index.saturating_add(1);
        routes.push(Route { from, to, geometry });
    }
    Ok(routes)
}

fn automatic(from: Point, to: Point, sides: Sides, index: u32) -> Geometry {
    if matches!(sides, Sides::RightTop) {
        let mut points = route(from, Some(Dir::Right), to, Some(Dir::Up), None);
        let extra = f64::from(index) * STANDOFF;
        for point in &mut points {
            if point.0 > from.0 {
                point.0 += extra;
            }
            if point.1 > to.1 {
                point.1 += extra;
            }
        }
        let label = Some((from.0 + STANDOFF + extra, to.1 + STANDOFF + extra));
        return Geometry::Automatic { points, label };
    }
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    // The distance between the anchors may have a different major axis than the
    // distance between the centres. Always leave along the selected sides.
    let horizontal = matches!(sides, Sides::LeftRight);
    if index == 0 {
        let (x, y) = if horizontal { (dx, 0.0) } else { (0.0, dy) };
        return Geometry::Automatic { points: route(from, Dir::from_vector(x, y), to, Dir::from_vector(-x, -y), None), label: None };
    }
    let offset = f64::from(index.div_ceil(2)) * if index.is_multiple_of(2) { -STANDOFF } else { STANDOFF };
    let (mx, my) = ((from.0 + to.0) * 0.5, (from.1 + to.1) * 0.5);
    let (points, label) = if horizontal {
        let (a, b, y) = (from.0 + dx * 0.25, to.0 - dx * 0.25, my + offset);
        (vec![from, (a, from.1), (a, y), (b, y), (b, to.1), to], (mx, y))
    } else {
        let (a, b, x) = (from.1 + dy * 0.25, to.1 - dy * 0.25, mx + offset);
        (vec![from, (from.0, a), (x, a), (x, b), (to.0, b), to], (x, my))
    };
    Geometry::Automatic { points, label: Some(label) }
}

fn row(index: usize, kind: &str, point: Point) -> Row {
    let mut row = Row { ix: u32::try_from(index + 1).ok(), row_type: Some(Arc::from(kind)), ..Row::default() };
    for (name, value) in [("X", point.0), ("Y", point.1)] {
        row.cells.insert(CellName::new(name), Cell::constant(Value::from_text(&number_text(value))).with_unit("IN"));
    }
    row
}

fn append(rows: &mut Rows, kind: &str, point: Point) {
    let index = rows.len();
    rows.push(Arc::new(row(index, kind, point)));
}

pub(super) fn draw(shape: &mut Shape, route: Route) {
    let Route { from, to, geometry: path } = route;
    let dx = to.0 - from.0;
    let dy = to.1 - from.1;
    let width = dx.hypot(dy);
    let angle = dy.atan2(dx);
    let (sin, cos) = angle.sin_cos();
    let local = |(x, y): Point| {
        let x = x - from.0;
        let y = y - from.1;
        (cos * x + sin * y, -sin * x + cos * y)
    };
    let sheet = Arc::make_mut(&mut shape.sheet);
    match &path {
        Geometry::Authored(_) => cell(sheet, "ConFixedCode", Value::from_text("2")),
        Geometry::Automatic { label, .. } => {
            if let Some(label) = label {
                // Follow the bends of loops and offset edges when a node moves. A leg
                // crossing a glued node still lets the engine choose a new route.
                cell(sheet, "ConFixedCode", Value::from_text("1"));
                let (x, y) = local(*label);
                length(sheet, "TxtPinX", x);
                length(sheet, "TxtPinY", y);
            }
            if shape.text.is_some() {
                // The live page heading recognised by draw::label on the next reroute.
                insert(sheet, "TxtAngle", Cell::with_formula("IF(FlipX=FlipY,1,-1)*(0 deg-Angle)", Some(Value::from_text(&number_text(-angle)))));
                cell(sheet, "TextBkgnd", Value::from_text("#FFFFFF"));
            }
        }
    }
    let Some(geometry) = sheet.sections.iter_mut().find(|section| section.name.as_str() == "Geometry") else { return };
    let out = &mut Arc::make_mut(geometry).rows;
    if let Geometry::Authored(splines) = path {
        for path in splines {
            let Some(first) = path.points.first().copied() else { continue };
            append(out, "MoveTo", local(path.start.unwrap_or(first)));
            if path.start.is_some_and(|point| point != first) {
                append(out, "LineTo", local(first));
            }
            for [a, b, point] in path.points.get(1..).unwrap_or_default().as_chunks::<3>().0 {
                let a = local(*a);
                let b = local(*b);
                let mut curve = row(out.len(), "NURBSTo", local(*point));
                for (name, value) in [("A", "0"), ("B", "1"), ("C", "0"), ("D", "1")] {
                    curve.cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)));
                }
                let (ax, ay, bx, by) = (number_text(a.0), number_text(a.1), number_text(b.0), number_text(b.1));
                let spline = format!("NURBS(1,3,1,1,{ax},{ay},0,1,{bx},{by},0,1)");
                curve.cells.insert(CellName::new("E"), Cell::constant(Value::from_text(&spline)).with_unit("NURBS"));
                out.push(Arc::new(curve));
            }
            if let Some(point) = path.end {
                append(out, "LineTo", local(point));
            }
        }
    } else if let Geometry::Automatic { points, .. } = path {
        for (index, point) in points.into_iter().enumerate() {
            let kind = if index == 0 { "MoveTo" } else { "LineTo" };
            append(out, kind, local(point));
        }
    }
    // The glue can change the connector's frame even when its bends are held.
    if let Some(last) = out.len().checked_sub(1).and_then(|index| out.get_mut(index)) {
        let last = Arc::make_mut(last);
        last.cells.insert(CellName::new("X"), Cell::with_formula("Width*1", Some(Value::from_text(&number_text(width)))).with_unit("IN"));
        last.cells.insert(CellName::new("Y"), Cell::constant(Value::from_text("0")).with_unit("IN"));
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic)]

    use super::*;

    #[test]
    fn parallel_bends_stay_outside_both_offset_boxes() {
        let input = br#"digraph { node [shape=box]; a [pos="0,0"]; b [pos="72,54"]; a -> b; a -> b }"#;
        let graph = diacraft_dot::read(input, 1_048_576).unwrap();
        let mut notes = Warnings::default();
        let nodes = super::super::positions(&graph, &mut notes).unwrap();
        for route in routes(&graph, &nodes, &mut notes).unwrap() {
            let Geometry::Automatic { points, .. } = route.geometry else { panic!("expected an automatic route") };
            for (x, y) in points {
                for area in nodes.iter().map(super::super::node_box) {
                    assert!(x <= area.x0 || x >= area.x1 || y <= area.y0 || y >= area.y1, "bend ({x}, {y}) is inside {area:?}");
                }
            }
        }
    }
}
