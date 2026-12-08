//! Group and ungroup. The rules are in `draw/group.rs` and `docs/editing-commands.md`.

use serde_json::{Value, json};

use super::params::{optional_whole, required_ids};
use super::{CommandSpec, has_document};
use crate::Session;
use crate::draw;
use crate::error::{Result, bad, failed};
use crate::undo_label;

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "shape.group",
            "Group Shapes",
            ["Home", "Arrange"],
            Some("Cmd+Shift+G"),
            "ids: array of whole numbers, the shapes to group, two at least, all in the page's drawing or all members of one group (not of a group with LockGroup, which is refused in words): \
             the group is a new shape whose frame is the box that holds them, in the place of the topmost, and an instance among them is given a local copy of its master's geometry and holds its width, height and pin as formulas of the group, as a file's nested instance does; \
             page: whole number, optional, the id of the page (default: the first page holding all the shapes)",
            has_document,
            group
        ),
        cmd!(
            "shape.ungroup",
            "Ungroup Shapes",
            ["Home", "Arrange"],
            Some("Cmd+Shift+U"),
            "ids: array of whole numbers, the shapes to ungroup: each one that holds members is taken apart, one level, and its members take its place \
             and draw where they did (a shape with no members is left alone). A group with LockGroup, and a group inside one, is not taken apart and is listed in the answer's locked, \
             with says, the words of why, and an ungroup of only such groups is refused in words; \
             page: whole number, optional, the id of the page (default: the first page holding all the shapes)",
            has_document,
            ungroup
        ),
        cmd!(
            "shape.convert_to_group",
            "Convert to Group",
            ["Home", "Arrange"],
            None,
            "ids: array of whole numbers, the shapes to convert, one at least: each SVG picture among them is replaced by one group of the shapes its SVG draws, where the picture showed them, \
             and the group takes the picture's place, layers, Shape Data, user and hyperlink rows, tooltip, text and locks, and what reached the picture (glue, formulas, containers, callouts, \
             comments) reaches it. A shape that is no SVG picture, one locked against deletion and one in a group locked against changes to its parts are left as they are, and a picture on a \
             locked layer is passed over: each is listed in skipped, and with nothing converted the call is refused in the words of the first. An SVG with content that has no editable form, and \
             one the SVG reader does not read, refuse the whole call, and nothing changes; \
             page: whole number, optional, the id of the page (default: the first page holding all the shapes). \
             One undo step, Convert to Group. Answers {page, converted: [{picture, group, shapes}], skipped: [{id, says}], notes}",
            has_document,
            convert_to_group
        ),
    ]
}

/// Turns the SVG pictures among the shapes into groups of their shapes (`draw/convert_group.rs`) → `{page, converted: [{picture, group, shapes}], skipped:
/// [{id, says}], notes}`.
fn convert_to_group(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.convert_to_group";
    let ids = required_ids(p, "ids", ID)?;
    let page = target_page(s, p, &ids, ID)?;
    let above = s.id_floor(page);
    let done =
        s.edit("Convert to Group", |doc| draw::convert_group::convert_to_group(doc, page, &ids, above).map_err(|problem| problem.into_engine(ID)))?;
    s.note_id(page, done.highest);
    let converted: Vec<Value> = done.converted.iter().map(|c| json!({ "picture": c.picture, "group": c.group, "shapes": c.shapes })).collect();
    let skipped: Vec<Value> = done.skipped.iter().map(|(id, says)| json!({ "id": id, "says": says })).collect();
    Ok(json!({ "page": page, "converted": converted, "skipped": skipped, "notes": done.notes }))
}

/// The page the command works on: the one named, else the first page holding all `ids`.
fn target_page(s: &Session, p: &Value, ids: &[u32], cmd: &str) -> Result<u32> {
    let named = optional_whole(p, "page", cmd)?;
    let doc = s.document().ok_or_else(|| failed(cmd, "no document open"))?;
    draw::page_holding(doc, named, ids).ok_or_else(|| bad(cmd, "the document has no pages"))
}

/// Makes a group of the shapes → `{page, id, members}`: the new group's `ID`, and how many shapes it holds.
fn group(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.group";
    let ids = required_ids(p, "ids", ID)?;
    let page = target_page(s, p, &ids, ID)?;
    // Members of a group whose LockGroup is on are not grouped apart: that would take them out of it. The call is refused whole, a group being one act.
    if let Some(doc) = s.document()
        && let Some(refusal) = draw::protect::grouping_refusal(doc, page, &ids).map_err(|problem| problem.into_engine(ID))?
    {
        return Err(refusal.into_engine(ID));
    }
    // The `ID` is above every one the session has given on the page and the file it saved from holds (`Session::id_floor`).
    let above = s.id_floor(page);
    let made = s.edit(undo_label::GROUP_SHAPES, |doc| draw::group_shapes(doc, page, &ids, above).map_err(|problem| problem.into_engine(ID)))?;
    s.note_id(page, made.id);
    Ok(json!({ "page": page, "id": made.id, "members": made.members }))
}

/// Takes the groups apart → `{page, ungrouped, ids}`: how many groups were taken apart, and the `ID`s of their members. When none was a group
/// the call is no undo step.
fn ungroup(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.ungroup";
    let ids = required_ids(p, "ids", ID)?;
    let page = target_page(s, p, &ids, ID)?;
    // A group whose LockGroup is on, and a group inside one, are not taken apart: passed over and listed, and a call of only such groups is refused.
    let (ids, passed) = {
        let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
        let (free, passed) = draw::protect::split_ungroup(doc, page, &ids).map_err(|problem| problem.into_engine(ID))?;
        if free.is_empty() && !passed.is_empty() {
            return Err(super::protect::refuse(ID, &passed, "ungrouped"));
        }
        (free, passed)
    };
    let mut out = s.edit_if(undo_label::UNGROUP_SHAPES, |doc| {
        let taken = draw::ungroup_shapes(doc, page, &ids).map_err(|problem| problem.into_engine(ID))?;
        Ok((json!({ "page": page, "ungrouped": taken.groups, "ids": taken.members }), taken.groups > 0))
    })?;
    super::protect::note(&passed, "ungrouped", &mut out);
    Ok(out)
}
