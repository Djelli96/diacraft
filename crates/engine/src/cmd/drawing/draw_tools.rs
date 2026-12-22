//! two ends (a line, an arc, a stroke of one segment) has each end that `begin` or `end` names glued to a connection point in the step that makes it.
//!
//! Lengths are paper inches on the page, as the other editing commands have them; the cells hold the page's drawing units, and the command turns them at its edge.

use diacraft_doc::Document;
use serde_json::{Value, json};

use crate::draw::pen::edit::{self, Ends, Side};
use crate::draw::pen::{self, DEFAULT_SMOOTHING, DEFAULT_TOLERANCE, MAX_STROKE_POINTS, P, Settings, Tool};
use crate::draw::{self, End, Problem, Which};
use crate::undo_label;

/// The command's own name, which a drawing that is no 1-D shape keeps as its undo step's name.
const DRAW_A_SHAPE: &str = "Draw a Shape";


/// What comes of the ends asked for: the glue to write, what the answer says of each, and why an end is not glued.
#[derive(Default)]
struct Ties {
    glue: Vec<(Which, End)>,
    answer: Vec<(&'static str, Value)>,
    notes: Vec<String>,
}

}

/// An end of a new shape that `shape.draw` is asked to glue: the parameter that names it, which end it is, and the connection point as the shape's id and the point's number.
type Asked = (&'static str, Which, (u32, u32));

impl Ties {
    /// Puts each end that can be glued on its connection point, before the stroke is fitted, so that the shape is made between the places its ends will have. An end that cannot be glued
    /// stays where the stroke has it. `k` is the drawing units to a paper inch.
    fn of(doc: &Document, page: u32, k: f64, asked: &[Asked], points: &mut [P]) -> Ties {
        let mut ties = Ties::default();
        for &(key, which, (id, point)) in asked {
            match draw::glue_place(doc, page, id, point) {
                Ok((x, y)) => {
                    let at = Some((x / k, y / k));
                    let (first, last) = if which == Which::Begin { (at, None) } else { (None, at) };
                    tied(points, first, last);
                    ties.glue.push((which, End::Shape { id, point: Some(point) }));
                    ties.answer.push((key, json!({ "id": id, "point": point })));
                }
                Err(problem) => {
                    ties.answer.push((key, Value::Null));
                    ties.notes.push(format!("the {key} is not glued: {}", problem.message));
                }
            }
        }
        ties
    }

    /// Adds to the command's answer, for each end asked for, the connection point it is glued to or null, and the reasons.
    fn tell(self, answer: &mut Value) {
        let Some(map) = answer.as_object_mut() else { return };
        for (key, value) in self.answer {
            map.insert(key.to_owned(), value);
        }
        if !self.notes.is_empty() {
            map.insert("notes".to_owned(), json!(self.notes));
        }
    }
}

    vec![
        cmd!(
            "shape.draw",
            DRAW_A_SHAPE,
            ["Home", "Tools", "Drawing Tools"],
            None,
            has_document,
            draw_command
        ),
        cmd!(
            "shape.close",
            "Close Shape",
            ["Draw", "Create"],
            None,
            "id: whole number, the shape whose open path is closed with a straight segment from its end vertex to its first, so that it takes the fill; \
}

/// The stroke `p` gives as `points`: an array of `[x, y]` pairs of numbers, at most [`MAX_STROKE_POINTS`] (counted before any is read).
fn points_of(p: &Value, cmd: &str) -> Result<Vec<P>> {
    let Some(Value::Array(items)) = p.get("points") else {
        return Err(bad(cmd, "`points` must be an array of [x, y] pairs, inches from the page's left and bottom edges"));
    };
    if items.len() > MAX_STROKE_POINTS {
        return Err(bad(cmd, format!("`points` holds at most {MAX_STROKE_POINTS} points, and this has {}", items.len())));
    }
    items
        .iter()
        .map(|item| match item {
            Value::Array(pair) => match pair.as_slice() {
                [Value::Number(x), Value::Number(y)] => match (x.as_f64(), y.as_f64()) {
                    (Some(x), Some(y)) if x.is_finite() && y.is_finite() => Ok((x, y)),
                    _ => Err(bad(cmd, "each point of `points` must be a pair of finite numbers")),
                },
                _ => Err(bad(cmd, "each point of `points` must be a pair of numbers: [x, y]")),
            },
            _ => Err(bad(cmd, "each point of `points` must be a pair of numbers: [x, y]")),
        })
        .collect()
/// The ends that `begin` and `end` name, each a connection point of a shape.
fn asked_ends(p: &Value, cmd: &str) -> Result<Vec<Asked>> {
    let mut asked = Vec::new();
    for (key, which) in [("begin", Which::Begin), ("end", Which::End)] {
        if p.get(key).is_none_or(Value::is_null) {
            continue;
        }
        // The scale is for a place, which this does not take.
        match end_of(p, key, cmd, 1.0)? {
            End::Shape { id, point: Some(point) } => asked.push((key, which, (id, point))),
            _ => return Err(bad(cmd, format!("`{key}` names a connection point of a shape: {{id, point}}"))),
        }
    }
    Ok(asked)
}
/// The first point of the stroke made `at`, and with `to` the last one.
fn tied(points: &mut [P], at: Option<P>, to: Option<P>) {
    if let (Some(at), Some(first)) = (at, points.first_mut()) {
        *first = at;
    }
    if let (Some(to), Some(last)) = (to, points.last_mut()) {
        *last = to;
    }
}

/// The vertex a path goes on from: `end` (the default) or `start`, and only with `continue`.
fn side_of(p: &Value, cmd: &str, continuing: bool) -> Result<Side> {
    let Some(word) = optional_text(p, "vertex", cmd)? else { return Ok(Side::End) };
    if !continuing {
        return Err(bad(cmd, "`vertex` is the vertex of a path that `continue` goes on from: give `continue` as well"));
    }
    match word.trim().to_ascii_lowercase().as_str() {
        "end" => Ok(Side::End),
        "start" => Ok(Side::Start),
        _ => Err(bad(cmd, format!("`vertex` must be start or end, not `{}`", shown(word)))),
    }
}

    // The rectangle and the ellipse tool make closed shapes, and a path that goes on has two segments: refused before anything is put on a point or fitted.
    if !asked.is_empty() && (continuing.is_some() || !tool.goes_on()) {
    // The id is above every one the session has given on the page and the file it saved from holds (`Session::id_floor`).
    let above = s.id_floor(page);
        }
        let first = points.first().copied();
        tied(&mut points, None, first);
    }
    }
    // The step's name is the reference's for the shapes it was read for: "Add 1-D Shape" for a drawn 1-D shape and "Add Rectangle" for the Rectangle
    // tool's; every other shape it draws keeps the command's own name.
    let label = if edit::one_d_of(&drawn).is_some() {
        undo_label::ADD_ONE_D_SHAPE
        undo_label::ADD_RECTANGLE
    } else {
        DRAW_A_SHAPE
    };
    let follow = s.apply_theme_to_new_shapes();
    let made = s.edit(label, |doc| {
        // The glue of the ends, as `connector.reconnect` writes it, in the same undo step.
        for (which, to) in &ties.glue {
            // The rows without the move to the first point: the path is already there.
            Ok(drawn.rows.into_iter().skip(1).collect())
        })
/// Draws a shape, or carries a path on → `{page, id, tool, rows, closed, continued, width, height}`: the size of the shape's box in inches. For each of `begin` and `end` given, the
/// answer has the same key with the connection point the end was glued to, or null with the reason in `notes`.
fn draw_command(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.draw";
        "rows": made.rows,
        "closed": made.closed,
        "continued": continued,
/// Closes the open path of a shape → `{page, id, rows, closed, width, height}`.
fn close_command(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.close";
    let id = required_u32(p, "id", ID)?;
    let named = optional_whole(p, "page", ID)?;
    let made = s.edit("Close shape", |doc| {
        let made = edit::close_shape(doc, page, id).map_err(|problem: Problem| problem.into_engine(ID))?;
        draw::fit_page(doc, page, &[id]).map_err(|problem| problem.into_engine(ID))?;
        Ok(made)
    })?;
    Ok(json!({ "page": page, "id": id, "rows": made.rows, "closed": made.closed, "width": made.width / k, "height": made.height / k }))
}
