//! Distribute: `shape.distribute`, which spaces shapes evenly and, with `guides`, holds them with guides. The rules are in `draw/distribute.rs`, `draw/distribute/guided.rs` and
//! `docs/editing-commands.md`.

use serde_json::{Value, json};

use super::params::{optional_bool, optional_label, optional_whole, page_for, required_ids};
use super::{CommandSpec, has_document, required_text};
use crate::Session;
use crate::draw::{self, Along, Way};
use crate::error::{Result, bad, failed};
use crate::undo_label;

pub(super) fn specs() -> Vec<CommandSpec> {
/// What the call names: the shapes, the way, what is made even, whether guides are made, the name of the undo step and the page.
struct Asked {
    ids: Vec<u32>,
    along: Along,
    way: Way,
    guides: bool,
    label: String,
    page: u32,
}

    vec![cmd!(
        "shape.distribute",
        "Distribute Shapes",
        ["Home", "Arrange"],
        None,
        "ids: array of whole numbers, three or more shapes: the first and the last along the way stay and the others move between them, and when the move locks hold all that is left to move it fails in the words that say why. \
         A group counts as one shape and a shape named with its group is left to it, and a guide, and a connector or a line glued at both ends, are not counted and not moved; \
         how: text, what is made even: across the page space_across (the gaps between the shapes), left, center or right (the edges or the middles), down it space_down, top, middle or bottom; \
         guides: true or false, optional, true to make a guide for each shape and glue the shape to it, so that moving the first or the last guide spaces the others again: the answer's guides are the guides \
         in the order of the shapes, held the shapes glued to them and loose those that could not be (a turned or flipped shape, a line, a member of a group, a shape a move lock kept off its guide), which stay where they are; \
         label: text, optional, the name of the one undo step (default Distribute Shapes, and the window's Distribute Horizontally and Distribute Vertically give Distribute Horizontal Spacing and Distribute Vertical Spacing); \
         page: whole number, optional, the id of the page (default: the first page holding all the shapes)",
        has_document,
        distribute
    )]
}

fn ask(s: &Session, p: &Value, cmd: &str) -> Result<Asked> {
    let ids = required_ids(p, "ids", cmd)?;
    let (along, way) = match required_text(p, "how", cmd)? {
        "space_across" => (Along::Horizontal, Way::Spacing),
        "left" => (Along::Horizontal, Way::Low),
        "center" => (Along::Horizontal, Way::Middle),
        "right" => (Along::Horizontal, Way::High),
        "space_down" => (Along::Vertical, Way::Spacing),
        "top" => (Along::Vertical, Way::Low),
        "middle" => (Along::Vertical, Way::Middle),
        "bottom" => (Along::Vertical, Way::High),
        _ => return Err(bad(cmd, "`how` must be `space_across`, `left`, `center`, `right`, `space_down`, `top`, `middle` or `bottom`")),
    };
    let guides = optional_bool(p, "guides", cmd)?.unwrap_or(false);
    let label = optional_label(p, cmd, undo_label::DISTRIBUTE_SHAPES)?;
    let named = optional_whole(p, "page", cmd)?;
    let doc = s.document().ok_or_else(|| failed(cmd, "no document open"))?;
    Ok(Asked { page: page_for(doc, named, &ids, cmd)?, ids, along, way, guides, label })
}

/// Spaces shapes evenly → `{page, moved, locked?, says?}`: how many moved, and the shapes their move locks held; with `guides` also `guides`, `held` and `loose`. When
/// the locks held all that was left to move it fails. Shapes already in place make no undo step, but for the guides of a call that makes them.
fn distribute(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.distribute";
    let Asked { ids, along, way, guides, label, page } = ask(s, p, ID)?;
    let above = if guides { s.id_floor(page) } else { 0 };
    let out = s.edit_if(&label, |doc| {
        if !guides {
            let done = draw::distribute_shapes(doc, page, &ids, along, way).map_err(|problem| problem.into_engine(ID))?;
            if done.moved > 0 {
                draw::fit_page(doc, page, &ids).map_err(|problem| problem.into_engine(ID))?;
            }
            super::protect::held_whole(ID, done.moved > 0, &done.locked)?;
            let mut out = json!({ "page": page, "moved": done.moved });
            super::shape::note_move_locks(&done.locked, &mut out);
            return Ok((out, done.moved > 0));
        }
        let done = draw::distribute_with_guides(doc, page, &ids, along, way, above).map_err(|problem| problem.into_engine(ID))?;
        draw::fit_page(doc, page, &ids).map_err(|problem| problem.into_engine(ID))?;
        super::protect::held_whole(ID, done.moved.moved > 0, &done.moved.locked)?;
        let mut out = json!({ "page": page, "moved": done.moved.moved, "guides": done.guides, "held": done.held, "loose": done.loose });
        super::shape::note_move_locks(&done.moved.locked, &mut out);
        Ok((out, true))
    })?;
    // No later shape takes the `ID` of a guide made here (`Session::id_floor`).
    if let Some(highest) =
        out["guides"].as_array().and_then(|list| list.iter().filter_map(Value::as_u64).filter_map(|id| u32::try_from(id).ok()).max())
    {
        s.note_id(page, highest);
    }
    Ok(out)
}
