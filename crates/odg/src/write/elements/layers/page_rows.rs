//! The `Layer` rows of one page as the drawing had them and as the model has them, matched: rows of the same
//! number and the same name, then rows of the same name in order, then a row left over on each side with the same number, which is a renamed row. A row of the baseline that is
//! left is removed. One pass for each of the three steps.

use std::collections::{HashMap, HashSet, VecDeque};

use diacraft_doc::Section;

use super::{Fate, ROW_BYTES, WORDS_HELD, name_of};
use crate::read::document::layers::PRODUCER_LAYERS;
use crate::write::{WriteError, WriteWork};

/// The rows of one page, the baseline's and the model's.
#[derive(Clone, Debug, Default)]
pub(crate) struct PageRows {
    /// The rows of the baseline in order: the number, the name and what became of it.
    pub before: Vec<(Option<u32>, String, Fate)>,
    /// The rows of the page now, in order.
    pub now: Vec<(Option<u32>, String)>,
}

/// A row of a `Layer` section that has a name: its number and its name.
pub(crate) type NamedRow<'a> = (Option<u32>, &'a str);

impl PageRows {
    /// The rows `before` and `now` of one page, matched. The rows and their names are charged to the memory a save may hold before they are copied.
    pub(crate) fn of<'a>(before: &[NamedRow<'a>], now: &[NamedRow<'a>], work: &mut WriteWork) -> Result<PageRows, WriteError> {
        let bytes = before.iter().chain(now).fold(0u64, |sum, (_, name)| sum.saturating_add(ROW_BYTES).saturating_add(2 * name.len() as u64));
        work.hold(bytes, WORDS_HELD)?;
        work.charge_steps(before.len().saturating_add(now.len()))?;
        let mut fates: Vec<Option<Fate>> = vec![None; before.len()];
        let mut used = vec![false; now.len()];
        let mut both: HashMap<NamedRow<'a>, VecDeque<usize>> = HashMap::new();
        for (at, row) in now.iter().enumerate() {
            both.entry(*row).or_default().push_back(at);
        }
        for (row, fate) in before.iter().zip(fates.iter_mut()) {
            if let Some(at) = both.get_mut(row).and_then(VecDeque::pop_front) {
                if let Some(taken) = used.get_mut(at) {
                    *taken = true;
                }
                *fate = Some(Fate::Stays);
            }
        }
        let mut named: HashMap<&str, VecDeque<usize>> = HashMap::new();
        for (at, ((_, name), taken)) in now.iter().zip(&used).enumerate() {
            if !*taken {
                named.entry(*name).or_default().push_back(at);
            }
        }
        for ((_, name), fate) in before.iter().zip(fates.iter_mut()) {
            if fate.is_none()
                && let Some(at) = named.get_mut(*name).and_then(VecDeque::pop_front)
            {
                if let Some(taken) = used.get_mut(at) {
                    *taken = true;
                }
                *fate = Some(Fate::Stays);
            }
        }
        let mut numbered: HashMap<u32, &str> = HashMap::new();
        for ((ix, name), taken) in now.iter().zip(&used) {
            if !*taken && let Some(ix) = ix {
                numbered.entry(*ix).or_insert(*name);
            }
        }
        let before = before
            .iter()
            .zip(fates)
            .map(|((ix, name), fate)| {
                let fate = fate.unwrap_or_else(|| ix.and_then(|ix| numbered.remove(&ix)).map_or(Fate::Removed, |new| Fate::Renamed(new.to_owned())));
                (*ix, (*name).to_owned(), fate)
            })
            .collect();
        Ok(PageRows { before, now: now.iter().map(|(ix, name)| (*ix, (*name).to_owned())).collect() })
    }

    /// Whether a row of the baseline is not a row of the page now under its own name.
    pub(crate) fn changed(&self) -> bool {
        self.before.iter().any(|(_, _, fate)| *fate != Fate::Stays)
    }

    /// The names of the baseline's rows that no row of the page has.
    pub(crate) fn gone(&self) -> HashSet<String> {
        let now: HashSet<&str> = self.now.iter().map(|(_, name)| name.as_str()).collect();
        self.before.iter().filter(|(_, name, _)| !now.contains(name.as_str())).map(|(_, name, _)| name.clone()).collect()
    }
}

/// The rows of `section` that have a name, in order, LibreOffice's five left out.
pub(crate) fn named(section: Option<&Section>) -> impl Iterator<Item = NamedRow<'_>> {
    let rows = section.into_iter().flat_map(|section| section.rows.iter());
    rows.filter_map(|row| name_of(row).map(|name| (row.ix, name))).filter(|(_, name)| !PRODUCER_LAYERS.contains(name))
}

/// [`named`], collected.
pub(crate) fn named_rows(section: Option<&Section>) -> Vec<NamedRow<'_>> {
    named(section).collect()
}
