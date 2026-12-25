//! What a save does to one `draw:layer` element of a layer set whose layer was renamed or removed.
//!
//! The k-th element of a name is the layer of the k-th row of that name on each page that reads the set (the rows are the elements in order, LibreOffice's five left out).
//! An element whose row a page still has stays; else the first page that renamed it gives it the new name; else it is taken out. One stays under its old name while markup
//! the reader keeps names it, and an element whose layer no page had is none of this.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::Section;

use super::{Fate, PageRows, ROW_BYTES, WORDS_HELD, flags_of, name_of};
use crate::read::document::layers::{PRODUCER_LAYERS, layer_row};
use crate::write::splice::has_bad_char;
use crate::write::{WriteError, WriteWork};

/// What a save does to one element of a layer set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum SetEdit {
    /// The element stays as it is.
    Keep,
    /// Its `draw:name` is written with this name.
    Rename(String),
    /// It is taken out of the set.
    Remove,
}

impl SetEdit {
    /// The edits of the set whose elements' names are `set`, in order, that the pages `pages` read; `kept` are the names that markup the reader keeps names.
    pub(crate) fn of_set(set: &[&str], pages: &[&PageRows], kept: &HashSet<String>, work: &mut WriteWork) -> Result<Vec<SetEdit>, WriteError> {
        // For each name and its number among the rows of that name: whether a page had it, whether a page has it now, and the first new name a page gave it.
        let mut uses: HashMap<(&str, usize), (bool, bool, Option<&str>)> = HashMap::new();
        for page in pages {
            let mut before: HashMap<&str, usize> = HashMap::new();
            for (_, name, fate) in &page.before {
                work.charge_steps(1)?;
                let at = before.entry(name.as_str()).or_default();
                let used = uses.entry((name.as_str(), *at)).or_default();
                *at += 1;
                used.0 = true;
                match fate {
                    Fate::Stays => used.1 = true,
                    Fate::Renamed(new) => {
                        used.2.get_or_insert(new.as_str());
                    }
                    Fate::Removed => {}
                }
            }
            // A row of the page beyond those the drawing had of its name is a page that has it too.
            let mut now: HashMap<&str, usize> = HashMap::new();
            for (_, name) in &page.now {
                work.charge_steps(1)?;
                let at = now.entry(name.as_str()).or_default();
                if *at >= before.get(name.as_str()).copied().unwrap_or(0) {
                    uses.entry((name.as_str(), *at)).or_default().1 = true;
                }
                *at += 1;
            }
        }
        let mut count: HashMap<&str, usize> = HashMap::new();
        let mut declared: HashSet<&str> = HashSet::new();
        let mut renames: Vec<(usize, &str)> = Vec::new();
        let mut edits = Vec::new();
        for (at, name) in set.iter().enumerate() {
            work.charge_steps(1)?;
            work.hold(ROW_BYTES.saturating_add(name.len() as u64), WORDS_HELD)?;
            let nth = count.entry(*name).or_default();
            let (had, has, renamed) = uses.get(&(*name, *nth)).copied().unwrap_or_default();
            *nth += 1;
            if !had || has || kept.contains(*name) {
                declared.insert(*name);
                edits.push(SetEdit::Keep);
            } else {
                edits.push(SetEdit::Remove);
                if let Some(new) = renamed {
                    renames.push((at, new));
                }
            }
        }
        // A name that the set declares already is not written a second time: the element is then removed.
        for (at, new) in renames {
            let writable = !new.is_empty() && !has_bad_char(new) && !new.contains('\r') && !PRODUCER_LAYERS.contains(&new);
            if writable
                && declared.insert(new)
                && let Some(edit) = edits.get_mut(at)
            {
                work.hold(ROW_BYTES.saturating_add(new.len() as u64), WORDS_HELD)?;
                *edit = SetEdit::Rename(new.to_owned());
            }
        }
        Ok(edits)
    }

    /// Whether any element is renamed or removed.
    pub(crate) fn any(edits: &[SetEdit]) -> bool {
        edits.iter().any(|edit| *edit != SetEdit::Keep)
    }

    /// The `Layer` section that the markup of a page gives after the edits of the set it reads (`section` before them): the rows of the elements renamed under their new names and
    /// none of those removed, numbered as the reader numbers them.
    pub(crate) fn rows_after(edits: &[SetEdit], section: Option<&Arc<Section>>, work: &mut WriteWork) -> Result<Option<Arc<Section>>, WriteError> {
        let Some(section) = section.filter(|_| SetEdit::any(edits)) else { return Ok(section.cloned()) };
        let mut out = Section::new("Layer", None);
        for (at, row) in section.rows.iter().enumerate() {
            work.charge_steps(1)?;
            let name = match edits.get(at) {
                Some(SetEdit::Remove) => continue,
                Some(SetEdit::Rename(new)) => new.as_str(),
                _ => name_of(row).unwrap_or_default(),
            };
            work.hold(ROW_BYTES.saturating_add(3 * name.len() as u64), WORDS_HELD)?;
            let (visible, print, protected) = flags_of(row);
            let ix = u32::try_from(out.rows.len()).unwrap_or(u32::MAX);
            out.rows.push(Arc::new(layer_row(ix, name, visible, print, protected)));
        }
        Ok((!out.rows.is_empty()).then(|| Arc::new(out)))
    }
}
