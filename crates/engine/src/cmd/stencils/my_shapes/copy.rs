//! Masters copied into a stencil of My Shapes: always added, never matched with one the stencil holds.
//!
//! A name the stencil holds already gains `.1`, `.2` and so on. The styles, colours and faces a master uses come with it (`bring_master`).

use std::sync::Arc;

use diacraft_doc::{Document, Master};

use crate::cmd::masters;
use crate::stencil::{Identity, bring_master};

/// The most masters a stencil open for editing may hold (section 11 of the design).
pub(crate) const MAX_STENCIL_MASTERS: usize = 4_096;

/// The most numbers tried for a name the stencil holds already: a stencil holds at most [`MAX_STENCIL_MASTERS`] masters, so one is free long before.
const MAX_SUFFIX: usize = MAX_STENCIL_MASTERS + 1;

/// A master to copy: the document it is in, and where.
pub(crate) struct Picked {
    pub doc: Document,
    pub position: usize,
}

/// A master that was added.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Added {
    /// Its `ID` in the target.
    pub id: u32,
    /// The name it was given.
    pub name: String,
    /// The name the master had where it was copied from.
    pub from: String,
    /// What the copy brought with it (styles, colours and faces), and what a person should know of it, in words.
    pub brought: usize,
    pub notes: Vec<String>,
}

/// The name a master is called by: its `Name`, else its `NameU`, else `Master`.
pub(crate) fn name_of_master(master: &Master) -> String {
    master.name.as_deref().or(master.name_u.as_deref()).filter(|n| !n.trim().is_empty()).map_or_else(|| "Master".to_owned(), str::to_owned)
}

/// A name no master of `doc` holds: `wanted`, else `wanted.1`, `wanted.2` and so on.
fn free_name(doc: &Document, wanted: &str) -> Option<String> {
    let held = |name: &str| masters::taken(doc, usize::MAX, name);
    if !held(wanted) {
        return Some(wanted.to_owned());
    }
    (1..=MAX_SUFFIX).map(|n| format!("{wanted}.{n}")).find(|name| !held(name))
}

/// Adds a copy of the master `picked` is to `target`, as a master of its own, named as the master was or `.1`, `.2` and so on after that where the target holds the name.
/// `stencil` is the name the stencil is called by, for the words of a refusal.
///
/// # Errors
/// In words, and the target is as it was: the stencil holds [`MAX_STENCIL_MASTERS`] masters, the master cannot be copied (a picture, an object or another part of its file, more than a copy reads),
/// or the master has no such place.
pub(crate) fn add_copy(target: &mut Document, picked: &Picked, stencil: &str) -> Result<Added, String> {
    add_copy_within(target, picked, stencil, MAX_STENCIL_MASTERS)
}

/// [`add_copy`] for a stencil that may hold `most` masters, which a test sets small.
pub(crate) fn add_copy_within(target: &mut Document, picked: &Picked, stencil: &str, most: usize) -> Result<Added, String> {
    if target.masters.len() >= most {
        return Err(format!("{stencil} holds {most} masters, the most a stencil may hold here."));
    }
    let master = picked.doc.masters.get(picked.position).ok_or("the stencil has no such master")?;
    let from = name_of_master(master);
    let name = free_name(target, &from).ok_or_else(|| format!("{stencil} has no name left for a copy of {from}."))?;
    // The copy is made from a copy of the source named as it will be, and brought with no identity to match by, so that no master of the target is taken for it.
    let mut source = picked.doc.clone();
    if let Some(slot) = source.masters.get_mut(picked.position) {
        let renamed = Arc::make_mut(slot);
        renamed.name = Some(Arc::from(name.as_str()));
        if renamed.name_u.is_some() {
            renamed.name_u.clone_from(&renamed.name);
        }
    }
    let identity = Identity { unique_is_unique: false, base_is_unique: false };
    let brought = bring_master(target, &source, picked.position, identity).map_err(|why| format!("{from} cannot be copied: {why}"))?;
    if !brought.added {
        return Err(format!("{from} cannot be copied: {stencil} holds it already."));
    }
    Ok(Added { id: brought.id, name, from, brought: brought.styles_added + brought.colours_added + brought.faces_added, notes: brought.notes })
}
