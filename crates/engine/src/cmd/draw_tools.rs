//! The drawing tools' side of the engine: `shape.draw` draws a shape with the Rectangle, Ellipse, Line, Freeform, Arc or Pencil tool from the points of a drag, or carries
//! a shape's path on from its end vertex or its first, and `shape.close` closes an open path. The rules are named in `draw/pen`, `stencil/drawn.rs` and `docs/editing-commands.md`. A new shape with
use super::params::{end_of, optional_number, optional_whole, page_for, units_per_inch};
use super::{CommandSpec, has_document, optional_text, required_text, required_u32};
use crate::Session;
use crate::error::{Result, bad, failed, shown};
pub(super) fn specs() -> Vec<CommandSpec> {
            "page: whole number, the id of the page; \
             tool: text, rectangle, ellipse, line, freeform, arc or pencil; \
             points: array of [x, y] pairs, inches from the page's left and bottom edges, at most 5000 of them: the rectangle, ellipse, line and arc tools read the first and the last (the two \
             ends of a drag: a rectangle's and an ellipse's opposite corners, a line's and an arc's ends), the pencil and the freeform tool read the whole stroke; \
             shift: true or false, optional (default false), Shift held: a square, a circle, or a straight segment from the first point held to a step of 45 degrees; \
             tolerance: number, optional, 0.0001 to 10 inches (default 0.03125), the most the lines and arcs of the pencil, or the curve of the freeform tool, may stand from the stroke; \
             smoothing: number, optional, 0 to 1 (default 0.5), how much the freeform stroke is smoothed before the curve is fitted; \
             continue: whole number, optional, the id of a shape on the page whose open path goes on from its end vertex (the line, arc, freeform and pencil tools): the first point is \
             taken to be that vertex, and the shape's box grows to the new path; \
             vertex: text, optional, start or end (default end), with continue: the vertex the path goes on from. From start the new segments come before the path and the stroke's last \
             point is the path's new first vertex; \
             close: true or false, optional (default false), the last point is put on the first vertex of the path (the stroke's own with the pencil and freeform tools, the shape's with \
             continue, the other vertex of it when vertex is start) and the path is closed and takes the fill; \
             begin: object, optional, {id, point}, the connection point the first end of the new shape is glued to in the same undo step: id a shape on the page, point the number of its \
             connection point from 0. Only a new shape with two ends takes it (a line, an arc, a pencil or freeform stroke of one segment), so it is refused for any other and with continue. \
             An end that cannot be glued (the shape or the point is not there, or the shape's layers allow no glue) stays where the points have it, and the result's notes say why; \
             end: object, optional, {id, point}, the same for the last end of the new shape",
             page: whole number, optional, the id of the page (default: the first page with the shape)",
            has_document,
            close_command
        ),
    ]
}

/// The drawing units to a paper inch on a page.
fn scale(s: &Session, page: u32) -> f64 {
    s.document().map_or(1.0, |doc| units_per_inch(doc, page))
}

/// A true-or-false parameter: `None` where it is left out or null.
fn flag(p: &Value, key: &str, cmd: &str) -> Result<Option<bool>> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Bool(b)) => Ok(Some(*b)),
        Some(_) => Err(bad(cmd, format!("`{key}` must be true or false"))),
    }
    let page = required_u32(p, "page", ID)?;
    let word = required_text(p, "tool", ID)?;
    let tool = Tool::from_name(word).ok_or_else(|| {
        bad(ID, format!("no tool `{}`; the tools are rectangle, ellipse, line, freeform, arc and pencil", crate::error::shown(word)))
    })?;
    let points = points_of(p, ID)?;
    let settings = Settings {
        shift: flag(p, "shift", ID)?.unwrap_or(false),
        tolerance: optional_number(p, "tolerance", ID)?.unwrap_or(DEFAULT_TOLERANCE),
        smoothing: optional_number(p, "smoothing", ID)?.unwrap_or(DEFAULT_SMOOTHING),
    };
    let close = flag(p, "close", ID)?.unwrap_or(false);
    let continuing = optional_whole(p, "continue", ID)?;
    let side = side_of(p, ID, continuing.is_some())?;
    let asked = asked_ends(p, ID)?;
    const TWO_ENDS: &str = "`begin` and `end` glue the two ends of a new line, arc or curve of one segment";
        return Err(bad(ID, format!("{TWO_ENDS}: they do not go with `continue`, nor with the rectangle or the ellipse tool")));
    }
    let mut ties = Ties::default();
    let k = scale(s, page);
    let fit = |points: &[P]| pen::draw(tool, points, &settings).and_then(|drawn| drawn.scaled(k));
    let (made, continued) = match continuing {
        None => {
            let mut points = points;
            if close {
                if !matches!(tool, Tool::Pencil | Tool::Freeform) {
                    return Err(bad(
                        ID,
                        "`close` closes the stroke of the pencil or the freeform tool; the other tools close a path with `continue`",
                    ));
            ties = Ties::of(s.document().ok_or_else(|| failed(ID, "no document open"))?, page, k, &asked, &mut points);
            let drawn = fit(&points).map_err(|problem| problem.into_engine(ID))?;
            if !asked.is_empty() && edit::one_d_of(&drawn).is_none() {
                return Err(bad(ID, format!("{TWO_ENDS}, and what this call draws has a box")));
            } else if tool == Tool::Rectangle {
                let made = edit::add_drawn_shape_above(doc, page, tool, &drawn, above).map_err(|problem| problem.into_engine(ID))?;
                // A page that has a theme gives it to the new shape (`theme/apply.rs`) unless Apply Theme to New Shapes is off, in the same undo step.
                crate::theme::new_shapes(doc, page, &[made.id], follow).map_err(|problem| problem.into_engine(ID))?;
                // The formatting set with nothing selected goes on the new shape, after the theme, in the same undo step (`formatting/next.rs`).
                crate::formatting::take_next_format(doc, page, made.id).map_err(|problem| problem.into_engine(ID))?;
                crate::draw::layers::join_active(doc, page, made.id).map_err(|problem| problem.into_engine(ID))?;
                    draw::reconnect_connector(doc, page, made.id, *which, to).map_err(|problem| problem.into_engine(ID))?;
                }
                // A page with Auto Size on grows to take the shape in (`draw/page_fit.rs`), in the same undo step.
                draw::fit_page(doc, page, &[made.id]).map_err(|problem| problem.into_engine(ID))?;
                Ok(made)
            })?;
            s.note_id(page, made.id);
            (made, false)
        }
        Some(id) => {
            if !tool.goes_on() {
                return Err(bad(
                    ID,
                    format!("`continue` goes on from the end of a path with the line, arc, freeform or pencil tool, not the {}", tool.name()),
                ));
            }
            let made = s.edit(undo_label::ADD_SEGMENT, |doc| {
                let made = edit::continue_shape(doc, page, id, side, close, |ends: Ends| {
                    // The stroke is tied to the vertex it goes on from, and with `close` to the other one: both are in drawing units, the stroke in inches.
                    let inches = |q: P| (q.0 / k, q.1 / k);
                    let (from, other) = ends.from(side);
                    let mut points = points;
                    tied(&mut points, Some(inches(from)), close.then(|| inches(other)));
                    let drawn = fit(&points)?;
                .map_err(|problem| problem.into_engine(ID))?;
                draw::fit_page(doc, page, &[id]).map_err(|problem| problem.into_engine(ID))?;
                Ok(made)
            })?;
            (made, true)
        }
    };
    let mut answer = json!({
        "page": page,
        "id": made.id,
        "tool": tool.name(),
        "width": made.width / k,
        "height": made.height / k,
    });
    ties.tell(&mut answer);
    Ok(answer)
}

    let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
    let page = page_for(doc, named, &[id], ID)?;
    let k = scale(s, page);
