//! The Data tab's Data Graphics: the sixteen styles (`data_graphic.designs`), applying one to shapes and taking it off (`data_graphic.apply`, `data_graphic.remove`) and what
//! the graphics of a page show (`data_graphic.list`). The rules are named in `draw/data_graphic/mod.rs` and in `docs/editing-commands.md`, "Data graphics".

use serde_json::{Value, json};

use super::params::{optional_number, optional_whole, page_for};
use super::{CommandSpec, always, has_document, optional_text, required_text};
use crate::Session;
use crate::draw::data_graphic::{self, Design, MAX_HOSTS, Request};
use crate::error::{Result, bad, failed};

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            query "data_graphic.designs",
            "Data Graphic Styles",
            ["Data", "Data Graphics"],
            None,
            "none",
            always,
            designs
        ),
        cmd!(
            "data_graphic.apply",
            "Data Graphics",
            ["Data", "Data Graphics"],
            None,
            "design: text, the id of a style in data_graphic.designs; \
             ids: array of 1 to 256 whole numbers, the shapes to give the graphic (a graphic among them stands for the shape it shows): each gets one below it, in place of any it had; \
             field: text, the name of the Shape Data row a style that follows a field follows (needed for estuary-gauge, ink-reservoir, tidal-orbit, harbor-dial and sail-tag, \
             and refused by the other styles, which show their sample values); \
             min: number, optional, the value a style that draws a number draws empty, in the field's unit, so 20 is 20% for a percentage (default 0); \
             max: number, optional, the value it draws full (default 100); \
             page: whole number, optional, the id of the page (default: the first page holding all the shapes of ids). \
             The graphic is a group of editable shapes and one undo step, and the shapes and their data are not changed. It follows the shape when it moves, is copied and is deleted with it",
            has_document,
            apply
        ),
        cmd!(
            "data_graphic.remove",
            "No Data Graphic",
            ["Data", "Data Graphics"],
            None,
            "ids: array of 1 to 256 whole numbers, shapes whose graphics to take off, or graphics; \
             page: whole number, optional, the id of the page (default: the first page holding all the shapes of ids). \
             The shapes and their data stay. Taking off nothing is no undo step",
            has_document,
            remove
        ),
        cmd!(
            query "data_graphic.list",
            "List Data Graphics",
            ["Data", "Data Graphics"],
            None,
            "id: whole number, optional, a shape: only its graphic (or the graphic it is); \
             page: whole number, optional, the id of the page (default: the first page with the shape, else the first page that is not a background)",
            has_document,
            list
        ),
    ]
}

fn design_json(d: &Design) -> Value {
    let (row, column) = d.place();
    let inks: Vec<String> = d.inks.iter().map(|ink| ink.hex()).collect();
    json!({
        "id": d.id,
        "name": d.name,
        "board": d.board(),
        "row": row,
        "column": column,
        "width": d.size.0,
        "height": d.size.1,
        "follows": d.follows.map(data_graphic::Follows::word),
        "linked": d.follows.is_some(),
        "inks": inks,
    })
}

/// → `{designs}`: in board order, each with what it follows (`min_max`, `text` or null for a style that shows its sample). The list does not depend on the document.
fn designs(_: &mut Session, _: &Value) -> Result<Value> {
    Ok(json!({ "designs": data_graphic::designs().iter().map(design_json).collect::<Vec<_>>() }))
}

/// The shapes a call names: `ids`, at most [`MAX_HOSTS`].
fn named(p: &Value, cmd: &str) -> Result<Vec<u32>> {
    let words = || bad(cmd, format!("`ids` must be an array of 1 to {MAX_HOSTS} shape ids"));
    let Some(Value::Array(items)) = p.get("ids") else { return Err(words()) };
    if items.is_empty() || items.len() > MAX_HOSTS {
        return Err(bad(cmd, format!("`ids` must be an array of 1 to {MAX_HOSTS} shape ids: at most {MAX_HOSTS} shapes at once")));
    }
    items.iter().map(|v| v.as_u64().and_then(|n| u32::try_from(n).ok()).ok_or_else(words)).collect()
}

fn page_of(s: &Session, p: &Value, ids: &[u32], cmd: &str) -> Result<u32> {
    let named = optional_whole(p, "page", cmd)?;
    let doc = s.document().ok_or_else(|| failed(cmd, "no document open"))?;
    page_for(doc, named, ids, cmd)
}

/// Gives shapes a data graphic → `{page, design, changed, linked, field, graphics: [{shape, graphic}]}`.
fn apply(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data_graphic.apply";
    let word = required_text(p, "design", ID)?;
    let design = data_graphic::design(word).ok_or_else(|| {
        let known: Vec<&str> = data_graphic::designs().iter().map(|d| d.id).collect();
        bad(ID, format!("there is no data graphic design `{}`; the designs are {}", crate::error::shown(word), known.join(", ")))
    })?;
    let ids = named(p, ID)?;
    let field = optional_text(p, "field", ID)?;
    let (min, max) = (optional_number(p, "min", ID)?, optional_number(p, "max", ID)?);
    let page = page_of(s, p, &ids, ID)?;
    // New ids are above every id the session has given on the page.
    let above = s.id_floor(page);
    let applied = s.edit("Data graphic", |doc| {
        data_graphic::apply(doc, page, &Request { design, ids: &ids, field, min, max, above }).map_err(|e| e.into_engine(ID))
    })?;
    s.note_id(page, applied.highest);
    let graphics: Vec<Value> = applied.made.iter().map(|m| json!({"shape": m.shape, "graphic": m.graphic})).collect();
    let field = design.follows.and(field).map(|f| f.strip_prefix("Prop.").unwrap_or(f));
    Ok(json!({"page": page, "design": design.id, "changed": true, "linked": design.follows.is_some(), "field": field, "graphics": graphics}))
}

/// Takes data graphics off → `{page, changed, removed}`.
fn remove(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data_graphic.remove";
    let ids = named(p, ID)?;
    let page = page_of(s, p, &ids, ID)?;
    let removed = s.edit_if("Remove data graphic", |doc| {
        let removed = data_graphic::remove(doc, page, &ids).map_err(|e| e.into_engine(ID))?;
        let changed = !removed.is_empty();
        Ok((removed, changed))
    })?;
    Ok(json!({"page": page, "changed": !removed.is_empty(), "removed": removed}))
}

/// The graphics of a page → `{page, graphics: [{graphic, shape, design, name, linked, field, min, max, share}]}`.
fn list(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data_graphic.list";
    let id = optional_whole(p, "id", ID)?;
    let page = page_of(s, p, id.as_slice(), ID)?;
    let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
    let found = data_graphic::list(doc, page, id).map_err(|e| e.into_engine(ID))?;
    let graphics: Vec<Value> = found
        .iter()
        .map(|i| {
            json!({
                "graphic": i.graphic, "shape": i.shape, "design": i.design, "name": i.name, "linked": i.linked,
                "field": i.field, "min": i.min, "max": i.max, "share": i.share,
            })
        })
        .collect();
    Ok(json!({"page": page, "graphics": graphics}))
}
