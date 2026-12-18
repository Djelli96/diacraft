//! `shape.rename` and `style.rename`: the name a person gives a shape or a style.

use std::sync::Arc;

use diacraft_doc::{Document, Shape, ShapeList, ShapeRef};
use serde_json::{Value, json};

use super::masters::set_raw;
use super::params::{optional_whole, page_for};
use super::{CommandSpec, has_document, required_text, required_u32};
use crate::draw::{self, Renaming};
use crate::error::{Result, bad, failed, shown};
use crate::{Session, undo_label};

/// The most characters of a name.
const MAX_NAME_CHARS: usize = 255;
/// The longest name another shape or style may hold and still be the same name in another case, in bytes: a longer one is no name a person can type.
const MAX_COMPARED_BYTES: usize = 4_096;

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "shape.rename",
            "Shape Name",
            ["Developer", "Shape Design"],
            None,
            "id: whole number, the shape to rename; page: whole number, optional, the id of the page (default: the first page that holds the shape); \
             name: text, the new name, trimmed, 1 to 255 characters with no control character, which no other shape of the same level (the page's top level or one group's members) holds in any case, \
             and which reads Sheet.<number> only with the shape's own id. \
             Name and NameU are written and marked as given by a person, and ID and text stay. A formula or link that read the shape by its old name reads it by Sheet.<ID>, so no value changes. \
             One undo step named Special Properties",
            has_document,
            rename_shape
        ),
        cmd!(
            "style.rename",
            "Rename Style",
            ["Developer", "Show/Hide"],
            None,
            "id: whole number, the id of the style sheet to rename; \
             name: text, the new name, trimmed, 1 to 255 characters with no control character, which no other style holds in any case. \
             A built-in style (No Style, Text Only, None, Normal, Guide, Theme, Connector) keeps its name. Name is written and NameU too where the two were equal and no formula reads the style by NameU. \
             Shapes hold a style by its ID, so none changes. One undo step named Rename Style",
            has_document,
            rename_style
        ),
    ]
}

/// A name a command may write: trimmed, 1 to [`MAX_NAME_CHARS`] characters and no control character.
fn checked_name(text: &str) -> std::result::Result<&str, &'static str> {
    let name = text.trim();
    // A name of more bytes than the longest one can hold in characters is refused without a pass over it.
    if name.is_empty() || name.len() > MAX_NAME_CHARS.saturating_mul(4) || name.chars().count() > MAX_NAME_CHARS {
        return Err("A name is 1 to 255 characters.");
    }
    if name.chars().any(char::is_control) {
        return Err("A name has no control character.");
    }
    Ok(name)
}

/// Whether `held` is `name` in any letter case.
fn same_name(held: Option<&str>, name: &str) -> bool {
    held.is_some_and(|held| held.len() <= MAX_COMPARED_BYTES && held.to_lowercase() == name.to_lowercase())
}

/// Why `name` cannot be the name of the shape of `ID` `id`: it reads `Sheet.<number>` with another number.
fn reads_as_another(name: &str, id: u32) -> Option<String> {
    let (word, number) = name.split_once('.')?;
    let other = word.eq_ignore_ascii_case("Sheet") && number.parse::<u64>().is_ok_and(|n| n != u64::from(id));
    other.then(|| format!("{} reads as the shape of that number: give the shape another name.", shown(name)))
}

/// Whether another shape of the level holds `name`, as its `Name` or its `NameU`, in any case.
fn held_by_a_peer(doc: &Document, at: &ShapeRef, name: &str) -> bool {
    let this = at.path.last().and_then(|p| usize::try_from(*p).ok());
    draw::level_of(doc, at).is_some_and(|list| {
        list.iter()
            .enumerate()
            .filter(|(place, shape)| Some(*place) != this && !shape.del)
            .any(|(_, shape)| same_name(shape.name.as_deref(), name) || same_name(shape.name_u.as_deref(), name))
    })
}

/// Renames a shape → `{id, page, name, was}`.
fn rename_shape(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.rename";
    let id = required_u32(p, "id", ID)?;
    let name = checked_name(required_text(p, "name", ID)?).map_err(|why| bad(ID, why))?.to_owned();
    if let Some(why) = reads_as_another(&name, id) {
        return Err(bad(ID, why));
    }
    let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
    let page = page_for(doc, optional_whole(p, "page", ID)?, &[id], ID)?;
    s.edit_if(undo_label::SPECIAL_PROPERTIES, |doc| {
        let at = draw::require_shape_ref(doc, page, id).map_err(|e| e.into_engine(ID))?;
        if held_by_a_peer(doc, &at, &name) {
            return Err(bad(ID, format!("{} is the name of another shape.", shown(&name))));
        }
        let shape = doc.shape(&at).ok_or_else(|| failed(ID, "the shape is no longer there"))?;
        let was = shape.name.as_deref().or(shape.name_u.as_deref()).map(str::to_owned);
        let answer = json!({ "id": id, "page": page, "name": name, "was": was });
        if shape.name.as_deref() == Some(name.as_str()) && shape.name_u.as_deref() == Some(name.as_str()) {
            return Ok((answer, false));
        }
        let renaming = Renaming::of(doc, page, &at, &name).map_err(|e| e.into_engine(ID))?;
        let shape = draw::shape_mut(doc, page, &at.path).ok_or_else(|| failed(ID, "the shape is no longer there"))?;
        write_shape_name(shape, &name);
        renaming.finish(doc).map_err(|e| e.into_engine(ID))?;
        Ok((answer, true))
    })
}

/// `Name` and `NameU` as a person gave them.
fn write_shape_name(shape: &mut Shape, name: &str) {
    let name: Arc<str> = Arc::from(name);
    shape.name = Some(Arc::clone(&name));
    shape.name_u = Some(name);
    set_raw(&mut shape.raw, "IsCustomName", "1");
    set_raw(&mut shape.raw, "IsCustomNameU", "1");
}

/// Renames a style sheet → `{id, name, was}`.
fn rename_style(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "style.rename";
    let id = required_u32(p, "id", ID)?;
    let name = checked_name(required_text(p, "name", ID)?).map_err(|why| bad(ID, why))?.to_owned();
    s.edit_if(undo_label::RENAME_STYLE, |doc| {
        let at = doc.styles.iter().position(|style| style.id == id).ok_or_else(|| bad(ID, format!("there is no style {id}")))?;
        let style = doc.styles.get(at).ok_or_else(|| failed(ID, "the style is no longer there"))?;
        if draw::is_built_in_style(style) {
            return Err(bad(ID, "A built-in style keeps its name."));
        }
        if doc.styles.iter().any(|other| other.id != id && (same_name(other.name.as_deref(), &name) || same_name(other.name_u.as_deref(), &name))) {
            return Err(bad(ID, format!("{} is the name of another style.", shown(&name))));
        }
        let was = style.name.as_deref().or(style.name_u.as_deref()).map(str::to_owned);
        let answer = json!({ "id": id, "name": name, "was": was });
        if style.name.as_deref() == Some(name.as_str()) {
            return Ok((answer, false));
        }
        // A formula reads a style by its `NameU`: that name stays where a formula reads it.
        let universal = style.name == style.name_u && style.name_u.as_deref().is_none_or(|held| !read_by_name(doc, held));
        let style = Arc::make_mut(doc.styles.get_mut(at).ok_or_else(|| failed(ID, "the style is no longer there"))?);
        style.name = Some(Arc::from(name.as_str()));
        set_raw(&mut style.raw, "IsCustomName", "1");
        if universal {
            style.name_u.clone_from(&style.name);
            set_raw(&mut style.raw, "IsCustomNameU", "1");
        }
        Ok((answer, true))
    })
}

/// Whether a formula anywhere in the drawing reads the style of the universal name `name` (`Styles!<name>!`).
fn read_by_name(doc: &Document, name: &str) -> bool {
    let sheet_reads = |sheet: &Arc<diacraft_doc::Sheet>| draw::reads_style(sheet, name);
    let shapes_read = |list: &ShapeList| {
        let mut stack: Vec<&ShapeList> = vec![list];
        while let Some(list) = stack.pop() {
            for shape in list.iter() {
                if sheet_reads(&shape.sheet) {
                    return true;
                }
                stack.push(&shape.children);
            }
        }
        false
    };
    sheet_reads(&doc.sheet)
        || doc.styles.iter().any(|style| sheet_reads(&style.sheet))
        || doc.pages.iter().any(|page| sheet_reads(&page.sheet) || shapes_read(&page.shapes))
        || doc.masters.iter().any(|master| sheet_reads(&master.sheet) || shapes_read(&master.shapes))
}

#[cfg(test)]
mod tests;
