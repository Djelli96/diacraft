
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{RowKey, Section};

/// The names of the rows of one section, as a sheet sees them through its master and styles.
#[derive(Debug, Default)]
pub(crate) struct RowNames {
    /// Every spelling a row of the section has.
    exact: HashSet<Arc<str>>,
    /// For each name folded to lower case, the spelling of the row that wins.
    best: HashMap<Box<str>, (Rank, Arc<str>)>,
}

/// What the rows of a section make of a name a reference spells.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Spelled {
    /// A row has exactly this name: the reference is right as it stands.
    Exact,
    /// No row has this name, and a row in another letter case does: the reference names that row.
    As(Arc<str>),
    /// No row has this name in any letter case.
    Nowhere,
}

/// Where a row stands among the rows that would match: the sheet it is on (0 is the nearest), its `IX` or else its place in the section, and its
/// place. Lower wins.
type Rank = (usize, u64, usize);

impl RowNames {
    /// Lists the named rows of `layers`, nearest first. `charge` is told the bytes of each name before it is listed and says whether to go on: a
    /// refused charge ends the listing, which holds what it reached. A row marked deleted (`Del`) is not a name.
    pub(crate) fn build(layers: &[&Arc<Section>], charge: &mut dyn FnMut(usize) -> bool) -> RowNames {
        let mut names = RowNames::default();
        'layers: for (depth, section) in layers.iter().enumerate() {
            for (place, row) in section.rows.iter().enumerate() {
                let Some(name) = &row.name else { continue };
                if row.del {
                    continue;
                }
                if !charge(name.len()) {
                    break 'layers;
                }
                let rank = (depth, row.ix.map_or(place as u64, u64::from), place);
                names.exact.insert(Arc::clone(name));
                let folded = fold(name).into_boxed_str();
                match names.best.get_mut(&folded) {
                    Some(held) if held.0 <= rank => {}
                    Some(held) => *held = (rank, Arc::clone(name)),
                    None => {
                        names.best.insert(folded, (rank, Arc::clone(name)));
                    }
                }
            }
        }
        names
    }

    /// What the rows make of `name`, whose folded form is `folded`.
    pub(crate) fn spell(&self, name: &str, folded: &str) -> Spelled {
        if self.exact.contains(name) {
            return Spelled::Exact;
        }
        match self.best.get(folded) {
            Some((_, spelling)) => Spelled::As(Arc::clone(spelling)),
            None => Spelled::Nowhere,
        }
    }
}

/// A name folded for a match without regard to letter case.
pub(crate) fn fold(name: &str) -> String {
    name.to_lowercase()
}

/// The spelling of the row that `name` names in the section the `layers` make up (nearest first, as `diacraft_doc::Resolver::section_layers` lists them), for a caller that has
/// no evaluator and no budget: the commands that give a row by name (`sheet.add_row`'s `after` and `before`, `sheet.delete_row`) and the cell `sheet.cell` and `sheet.set_cell`
/// address through a row's name, so that a command and a formula read the same row.
///
/// **A row that spells `name` exactly is the row, a deleted one too**: the name is not read as its twin in another case for a row that was deleted here, as the evaluator reads
/// a row deleted at its nearest step (`Lookup::Deleted`), not as the twin. Otherwise the row that wins among those that spell it in another case, as the evaluator's index of
/// the section's rows ranks them (the nearer sheet, then the lower `IX`, then the earlier place). `None` when no row has the name in any letter case. The listing costs one pass
/// over the rows of the layers, which the caller has already made.
pub fn spell_row(layers: &[&Arc<Section>], name: &str) -> Option<Arc<str>> {
    let exact = RowKey::name(name);
    if layers.iter().any(|section| section.row(&exact).is_some()) {
        return Some(Arc::from(name));
    }
    match RowNames::build(layers, &mut |_| true).spell(name, &fold(name)) {
        Spelled::As(spelling) => Some(spelling),
        Spelled::Exact => Some(Arc::from(name)),
        Spelled::Nowhere => None,
    }
}

#[cfg(test)]
