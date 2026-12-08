//! `shape.actions` and `shape.run_action`: the items of a shape's shortcut menu, which are the rows of its `Actions` section, and the choice of one. The rules are
//! (`draw/actions.rs`): an item runs the behaviour its built-in master declares for the row, or a formula that is a call of an application command DiaCraft has a command for.
//! No formula is worked out and no code of a file is run to find out. A dialog is named in the answer and never opened by a command.

use serde_json::{Value, json};

use super::params::{optional_whole, page_for};
use super::{CommandSpec, arrange, has_document, required_text, required_u32};
use crate::Session;
use crate::draw::actions::{self, Behaviour, Dialog, Effect, Item, RowBehaviour};
use crate::error::{Result, failed};
use crate::undo_label;

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            query "shape.actions",
            "Shape Actions",
            [],
            None,
            "id: whole number, the shape; page: whole number, optional, the id of the page (default: the first page with the shape). \
             Answers {page, id, items}: the items of the shape's shortcut menu in the order it shows them, those of its own Actions rows and its master's, each {row, label, menu, enabled, checked, begins_group, at_bottom, effect, why}: \
             row is the name of the row (what shape.run_action takes), label the text the menu shows and menu the cell's text (a leading % puts an item at the bottom and the label lacks it), \
             checked and begins_group (a separator goes above) as the row says, effect what the item does when DiaCraft can run it (shape_data, flip_horizontal, flip_vertical, bring_forward, bring_to_front, send_backward, send_to_back, or an effect the built-in master of the shape declares for the row: restore_default_size, choose, toggle, step, ask_shape_data, line_ends or a stencil's own word, else null) \
             and why the words that say why it cannot be chosen (null when it can): a disabled or read-only row, a formula DiaCraft does not run, or an item with no formula, whose effect is not yet known. \
             Invisible rows and rows with no text are left out, and a shape with more than 256 Actions rows is refused in words",
            has_document,
            list
        ),
        cmd!(
            "shape.run_action",
            "Run Shape Action",
            [],
            None,
            "id: whole number, the shape; row: text, the name of a row shape.actions lists, in any letter case; page: whole number, optional, the id of the page (default: the first page with the shape). \
             Chooses the item. A behaviour the shape's built-in master declares for the row runs while the row holds no formula or the master's own: it writes cells of this shape alone, all or nothing and one undo step, and answers changed (false for a choice already made, which is no step), or writes nothing and answers opens with the dialog's word (ask_shape_data with rows, line_ends, or a stencil's own), which a window opens and a program does not. \
             Otherwise only a formula that is the one call DOCMD(n) of an application command DiaCraft has a command for runs (1045 to 1048 the order of the shapes, 1057 and 1058 the flips, 1312 the Shape Data window): \
             no other formula is worked out and no code of a file is run. A flip or a change of order is one undo step, as that command is, and the Shape Data item writes nothing and answers opens shape_data, which a window opens and a program does not. \
             Answers {page, id, row, effect} (with opens, changed, or the command's own answer under result). An item that cannot be chosen is refused in words and changes nothing",
            has_document,
            run
        ),
        cmd!(
            "shape.restore_default_size",
            "Set to Default Size",
            [],
            None,
            "id: whole number, the shape; page: whole number, optional, the id of the page (default: the first page with the shape). \
             Sets Width and Height back to the User.DefaultWidth and User.DefaultHeight of the shape (a constant times its DropOnPageScale), the pin kept, for a shape whose built-in master declares this effect, whether or not its menu shows the row. \
             Refused in words, with nothing changed, where the row is disabled, read only or holds a formula of its own, on a locked layer, against a size lock or GUARD, and for a default size that is missing or not more than 0. \
             Answers {page, id, effect, changed} (notes: in words, the containers on locked layers that were not fitted). A shape at its default size is no undo step. Opens nothing",
            has_document,
            restore
        ),
    ]
}

/// The page the shape is on: the one named, else the first with the shape.
fn target(s: &Session, p: &Value, cmd: &str) -> Result<(u32, u32)> {
    let id = required_u32(p, "id", cmd)?;
    let named = optional_whole(p, "page", cmd)?;
    let doc = s.document().ok_or_else(|| failed(cmd, "no document open"))?;
    Ok((page_for(doc, named, &[id], cmd)?, id))
}

fn item_json(item: &Item) -> Value {
    json!({
        "row": item.row,
        "label": item.label,
        "menu": item.menu,
        "enabled": item.enabled(),
        "checked": item.checked,
        "begins_group": item.begins_group,
        "at_bottom": item.at_bottom,
        "effect": item.word().filter(|_| item.enabled()),
        "why": item.why.as_ref().map(actions::Reason::words),
    })
}

/// → `{page, id, items}`.
fn list(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.actions";
    let (page, id) = target(s, p, ID)?;
    let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
    let items = actions::menu(doc, page, id).map_err(|problem| problem.into_engine(ID))?;
    Ok(json!({ "page": page, "id": id, "items": items.iter().map(item_json).collect::<Vec<_>>() }))
}

/// → `{page, id, row, effect, opens}` for the Shape Data item, else `{page, id, row, effect, result}`.
fn run(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.run_action";
    let (page, id) = target(s, p, ID)?;
    let row = required_text(p, "row", ID)?;
    let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
    let item = actions::item(doc, page, id, row).map_err(|problem| problem.into_engine(ID))?;
    if let Some(why) = &item.why {
        return Err(failed(ID, format!("`{}` cannot be chosen: {}", crate::error::shown(&item.label), why.words())));
    }
    if item.own.is_some() {
        return run_own(s, page, id, &item);
    }
    let effect = item.effect.ok_or_else(|| failed(ID, "the item has no command DiaCraft runs"))?;
    let mut answer = json!({ "page": page, "id": id, "row": item.row, "effect": effect.word() });
    let result = match effect {
        Effect::ShapeData => None,
        Effect::FlipVertical => Some(arrange::flip(s, &json!({ "ids": [id], "axis": "vertical", "page": page }))?),
        Effect::FlipHorizontal => Some(arrange::flip(s, &json!({ "ids": [id], "axis": "horizontal", "page": page }))?),
        Effect::BringForward => Some(arrange::order(s, &json!({ "ids": [id], "to": "forward", "page": page }))?),
        Effect::BringToFront => Some(arrange::order(s, &json!({ "ids": [id], "to": "front", "page": page }))?),
        Effect::SendBackward => Some(arrange::order(s, &json!({ "ids": [id], "to": "backward", "page": page }))?),
        Effect::SendToBack => Some(arrange::order(s, &json!({ "ids": [id], "to": "back", "page": page }))?),
    };
    if let Some(map) = answer.as_object_mut() {
        match result {
            Some(result) => map.insert("result".to_owned(), result),
            None => map.insert("opens".to_owned(), json!("shape_data")),
        };
    }
    Ok(answer)
}

/// Runs the behaviour a built-in master declares for the row of `item`.
fn run_own(s: &mut Session, page: u32, id: u32, item: &Item) -> Result<Value> {
    const ID: &str = "shape.run_action";
    let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
    let rows = actions::declared_rows_of(doc, page, id);
    let declared = actions::row_of(&rows, &item.row).ok_or_else(|| failed(ID, "the item has no command DiaCraft runs"))?;
    let behaviour = declared.behaviour;
    let mut answer = json!({ "page": page, "id": id, "row": item.row, "effect": behaviour.word() });
    let label = match behaviour {
        Behaviour::Open(dialog) => {
            if let Some(map) = answer.as_object_mut() {
                map.insert("opens".to_owned(), json!(dialog.word()));
                if let Dialog::ShapeData(rows) = dialog {
                    map.insert("rows".to_owned(), json!(rows));
                }
            }
            return Ok(answer);
        }
        Behaviour::RestoreDefaultSize => "Set to Default Size",
        Behaviour::Choose { .. } | Behaviour::Toggle { .. } | Behaviour::Step { .. } | Behaviour::Run(_) | Behaviour::Make(_) => {
            undo_label::SHAPE_ACTION
        }
    };
    apply_effect(s, ID, label, (page, id), (declared.row, behaviour, &rows), answer)
}

/// Makes the writes of a declared behaviour as one undo step, none where nothing changes, and says in `changed` which it was.
fn apply_effect(
    s: &mut Session,
    command: &str,
    label: &str,
    (page, id): (u32, u32),
    (row, behaviour, rows): (&str, Behaviour, &[RowBehaviour]),
    mut answer: Value,
) -> Result<Value> {
    let revision = s.revision();
    // Any shape the effect makes takes an `ID` above every one the session has given on the page and the file it saved from holds (`Session::id_floor`).
    let above = s.id_floor(page);
    let mut answer = s.edit_if(label, |doc| {
        let passed = actions::apply::run(doc, (page, id), row, behaviour, rows, above).map_err(|problem| problem.into_engine(command))?;
        super::container::note_locked(doc, page, &passed, &mut answer).map_err(|problem| problem.into_engine(command))?;
        Ok((answer, true))
    })?;
    // The `ID`s it gave are noted as given.
    if matches!(behaviour, Behaviour::Make(_))
        && let Some((highest, _)) = s.page_stats(page)
    {
        s.note_id(page, highest);
    }
    if let Some(map) = answer.as_object_mut() {
        map.insert("changed".to_owned(), json!(s.revision() != revision));
    }
    Ok(answer)
}

/// `shape.restore_default_size`: the effect of a Set to Default Size row, asked for directly.
fn restore(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.restore_default_size";
    let (page, id) = target(s, p, ID)?;
    let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
    let (row, rows) = actions::restoring_row(doc, page, id).map_err(|problem| problem.into_engine(ID))?;
    let answer = json!({ "page": page, "id": id, "effect": Behaviour::RestoreDefaultSize.word() });
    apply_effect(s, ID, "Set to Default Size", (page, id), (row, Behaviour::RestoreDefaultSize, &rows), answer)
}
