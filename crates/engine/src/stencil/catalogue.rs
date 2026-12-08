//! The built-in catalogue that the commands read, and the indexes that find a master in it.
//!
//! **The descriptors are static data, and nothing here makes a master.** A listing and a search read the descriptors once each, in the catalogue's order. A lookup by id or by name used to
//! walk the catalogue for each master it was asked for, making two strings for each descriptor it passed: with six thousand masters that is milliseconds for one drop, and seconds where
//! one is looked up for each entry of a list. [`Index`] answers it with one read of a table.
//!
//! **The index.** Made once, by the first lookup that asks, and never changed (the catalogue is static, and a stencil that is closed or a file is no part of it). It holds references to the
//! descriptors and the compared form of their ids and names, at most [`MAX_INDEXED_MASTERS`] masters: a larger catalogue is walked, which answers the same. A test holds the index to a
//! walk for every id and name in every spelling, and the bytes it takes to a bound.
//!
//! **The families** (`family.rs`) say besides what they know of masters by identity, their aliases, their search words and their finisher; each is read into a table made once, when first
//! asked. **A lookup is in this order**: the ids and names of the shown masters (the first in the catalogue's order), then the aliases, then the ids and names of the hidden
//! masters. **A stencil's listing** is its own masters, or the [`Member`]s it names (a master another stencil defines among them), resolved once by one walk of the catalogue, with no lookup
//! and no index ([`Catalogue::listed`]).

use std::collections::HashMap;
use std::sync::{LazyLock, OnceLock};

use super::family::{Alias, BuiltGroup, Context, FAMILIES, Family, ShapeChange};
use super::meta::Catalog;
use super::{MasterSpec, StencilSpec, keywords, line_ends, work};

/// The most masters the index holds, the hidden line ends included: a catalogue past it is walked. The 0.2.6 catalogue is planned at about six thousand.
pub(super) const MAX_INDEXED_MASTERS: usize = 65_536;

/// `text` as a lookup compares it: white space round it gone, the ASCII letters in lower case, a space and a hyphen as an underscore.
pub(super) fn simple(text: &str) -> String {
    text.trim().to_ascii_lowercase().replace([' ', '-'], "_")
}

/// Whether `text` compares as `wanted`, which is in the form [`simple`] gives already. No string is made: a walk of the catalogue allocates nothing.
pub(super) fn is_simple(text: &str, wanted: &str) -> bool {
    let compared = text.trim().bytes().map(|b| match b {
        b' ' | b'-' => b'_',
        other => other.to_ascii_lowercase(),
    });
    compared.eq(wanted.bytes())
}

/// Whether the master's id or name compares as `wanted`.
fn named_as(master: &MasterSpec, wanted: &str) -> bool {
    is_simple(master.id, wanted) || is_simple(master.name, wanted)
}

/// The first shown master of `masters` whose id or name compares as `wanted`, and the first hidden one met before it: one walk.
fn first_of(masters: impl Iterator<Item = &'static MasterSpec>, wanted: &str) -> (Option<&'static MasterSpec>, Option<&'static MasterSpec>) {
    let mut hidden = None;
    for master in masters {
        if named_as(master, wanted) {
            if !master.is_hidden() {
                return (Some(master), hidden);
            }
            hidden = hidden.or(Some(master));
        }
    }
    (None, hidden)
}

/// What the index finds a master by.
struct Index {
    /// The exact id of every shipped master and of every hidden line end, the first of an id.
    ids: HashMap<&'static str, &'static MasterSpec>,
    /// The id and the name of every shipped master in the compared form, the shown masters' first, then the aliases', then the hidden masters': the first of each.
    keys: HashMap<Box<str>, &'static MasterSpec>,
}

impl Index {
    /// The index of `stencils` and the hidden line ends; `None` when they hold more than `cap` masters.
    fn new(stencils: &'static [StencilSpec], families: &'static [&'static Family], cap: usize) -> Option<Index> {
        let count = stencils.iter().map(|s| s.masters().len()).fold(line_ends::MASTERS.len(), usize::saturating_add);
        if count > cap {
            return None;
        }
        let mut ids: HashMap<&'static str, &'static MasterSpec> = HashMap::with_capacity(count);
        let mut keys: HashMap<Box<str>, &'static MasterSpec> = HashMap::with_capacity(count.saturating_mul(2));
        let mut hidden: Vec<&'static MasterSpec> = Vec::new();
        for master in stencils.iter().flat_map(|s| s.masters()) {
            work::indexed();
            ids.entry(master.id).or_insert(master);
            if master.is_hidden() {
                hidden.push(master);
                continue;
            }
            for key in [simple(master.id), simple(master.name)] {
                keys.entry(key.into_boxed_str()).or_insert(master);
            }
        }
        for master in line_ends::MASTERS.iter() {
            work::indexed();
            ids.entry(master.id).or_insert(master);
        }
        for alias in aliases(families).filter(|a| a.stencil.is_none()) {
            if let Some(target) = ids.get(alias.master).copied() {
                keys.entry(simple(alias.key).into_boxed_str()).or_insert(target);
            }
        }
        for master in hidden {
            for key in [simple(master.id), simple(master.name)] {
                keys.entry(key.into_boxed_str()).or_insert(master);
            }
        }
        Some(Index { ids, keys })
    }

    /// About how many bytes the two tables and their keys take: a table holds its entries and a byte of control for each, in room for eight sevenths of its capacity (the standard
    /// library's), and a key holds its own text.
    #[cfg(feature = "test-support")]
    fn held_bytes(&self) -> usize {
        let table = |entry: usize, room: usize| (room.saturating_mul(8) / 7).saturating_mul(entry + 1);
        let text = self.keys.keys().map(|k| k.len()).fold(0_usize, usize::saturating_add);
        table(size_of::<(&str, &MasterSpec)>(), self.ids.capacity())
            .saturating_add(table(size_of::<(Box<str>, &MasterSpec)>(), self.keys.capacity()))
            .saturating_add(text)
    }
}

/// The aliases of `families`, in order.
fn aliases(families: &'static [&'static Family]) -> impl Iterator<Item = &'static Alias> {
    families.iter().flat_map(|f| f.aliases.iter())
}

/// What the families say of masters, by identity.
#[derive(Default)]
struct Known {
    catalog: HashMap<(u16, u16), &'static Catalog>,
    finishers: HashMap<(u16, u16), ShapeChange>,
}

impl Known {
    fn new(families: &'static [&'static Family]) -> Known {
        let mut known = Known::default();
        for family in families {
            for (identity, catalog) in family.catalog {
                known.catalog.entry(*identity).or_insert(catalog);
            }
            let Some(finish) = family.finish else { continue };
            let own = family.stencils.iter().flat_map(|s| s.masters()).map(|m| m.identity);
            for identity in own.chain(family.catalog.iter().map(|(identity, _)| *identity)) {
                known.finishers.entry(identity).or_insert(finish);
            }
        }
        known
    }
}

/// The words a search reads of a master besides its name, and the aliases of the families, by master id.
type Words = HashMap<&'static str, Vec<(Option<&'static str>, &'static str)>>;

/// A catalogue: its stencils in order, the families that say what is known of them, and the tables made when first asked.
pub(super) struct Catalogue {
    stencils: &'static [StencilSpec],
    families: &'static [&'static Family],
    cap: usize,
    index: OnceLock<Option<Index>>,
    known: OnceLock<Known>,
    /// The listings of the stencils that name their members, resolved.
    listed: OnceLock<HashMap<&'static str, Vec<&'static MasterSpec>>>,
    /// The searched aliases of each master.
    words: OnceLock<Words>,
    /// The contexts of the memberships, by stencil and master id.
    contexts: OnceLock<HashMap<(&'static str, &'static str), &'static Context>>,
    /// The id of the stencil that holds the master of a GUID, made when a drawing first asks (`stencil_of_guid`).
    guids: OnceLock<HashMap<String, &'static str>>,
}

/// The masters a stencil lists, in order ([`Catalogue::listed`]).
#[derive(Clone)]
pub(super) enum Listed {
    Own(std::slice::Iter<'static, MasterSpec>),
    Members(std::slice::Iter<'static, &'static MasterSpec>),
}

impl Iterator for Listed {
    type Item = &'static MasterSpec;

    fn next(&mut self) -> Option<&'static MasterSpec> {
        match self {
            Listed::Own(masters) => masters.next(),
            Listed::Members(members) => members.next().copied(),
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        match self {
            Listed::Own(masters) => masters.size_hint(),
            Listed::Members(members) => members.size_hint(),
        }
    }
}

impl ExactSizeIterator for Listed {}

impl Catalogue {
    /// A catalogue of these stencils that knows nothing but what they hold: no family.
    #[cfg(test)]
    pub(super) fn new(stencils: &'static [StencilSpec]) -> Catalogue {
        Catalogue::capped(stencils, MAX_INDEXED_MASTERS)
    }

    /// [`Catalogue::new`] whose index holds at most `cap` masters.
    #[cfg(test)]
    pub(super) fn capped(stencils: &'static [StencilSpec], cap: usize) -> Catalogue {
        Catalogue::of(stencils, &[], cap)
    }

    /// The stencils with the families that say what is known of them.
    pub(super) fn with_families(stencils: &'static [StencilSpec], families: &'static [&'static Family]) -> Catalogue {
        Catalogue::of(stencils, families, MAX_INDEXED_MASTERS)
    }

    fn of(stencils: &'static [StencilSpec], families: &'static [&'static Family], cap: usize) -> Catalogue {
        Catalogue {
            stencils,
            families,
            cap,
            index: OnceLock::new(),
            known: OnceLock::new(),
            listed: OnceLock::new(),
            words: OnceLock::new(),
            contexts: OnceLock::new(),
            guids: OnceLock::new(),
        }
    }

    /// The shipped stencils, in the order the Shapes window lists them.
    pub(super) fn stencils(&self) -> &'static [StencilSpec] {
        self.stencils
    }

    /// Every master of every shipped stencil, in the catalogue's order: the definitions, each once.
    pub(super) fn masters(&self) -> impl Iterator<Item = &'static MasterSpec> {
        self.stencils.iter().flat_map(|s| s.masters())
    }

    fn index(&self) -> Option<&Index> {
        self.index.get_or_init(|| Index::new(self.stencils, self.families, self.cap)).as_ref()
    }

    fn known(&self) -> &Known {
        self.known.get_or_init(|| Known::new(self.families))
    }

    /// About how many bytes the index takes; `None` where the catalogue is too large for one.
    #[cfg(feature = "test-support")]
    pub(super) fn index_bytes(&self) -> Option<usize> {
        self.index().map(Index::held_bytes)
    }

    /// The first shipped master whose id or name compares as `wanted` (in the form [`simple`] gives), in the order: a shown one, an alias, a hidden one.
    pub(super) fn find(&self, wanted: &str) -> Option<&'static MasterSpec> {
        work::lookup();
        if let Some(index) = self.index() {
            return index.keys.get(wanted).copied().inspect(|_| work::examined());
        }
        let (shown, hidden) = first_of(self.masters().inspect(|_| work::examined()), wanted);
        shown
            .or_else(|| aliases(self.families).filter(|a| a.stencil.is_none() && is_simple(a.key, wanted)).find_map(|a| self.find_exact(a.master)))
            .or(hidden)
    }

    /// The first master with this exact id among the shipped ones and then the hidden line ends.
    pub(super) fn find_exact(&self, id: &str) -> Option<&'static MasterSpec> {
        work::lookup();
        match self.index() {
            Some(index) => index.ids.get(id).copied().inspect(|_| work::examined()),
            None => self.masters().chain(line_ends::MASTERS.iter()).inspect(|_| work::examined()).find(|m| m.id == id),
        }
    }

    /// The master `wanted` (in the form [`simple`] gives) means in the listing of `stencil`: a shown master of it, an alias held in it (whose master may be listed elsewhere), an
    /// alias held everywhere whose master it lists, then a hidden master of it.
    pub(super) fn find_in(&'static self, stencil: &StencilSpec, wanted: &str) -> Option<&'static MasterSpec> {
        work::lookup();
        let (shown, hidden) = first_of(self.listed(stencil).inspect(|_| work::examined()), wanted);
        shown
            .or_else(|| {
                let scoped = aliases(self.families).find(|a| a.stencil == Some(stencil.id) && is_simple(a.key, wanted));
                scoped.and_then(|a| self.find_exact(a.master))
            })
            .or_else(|| {
                let mut everywhere = aliases(self.families).filter(|a| a.stencil.is_none() && is_simple(a.key, wanted));
                everywhere.find_map(|a| self.listed(stencil).inspect(|_| work::examined()).find(|m| m.id == a.master))
            })
            .or(hidden)
    }

    /// The masters `stencil` lists, in order: its own, or the members it names that a stencil of the catalogue defines.
    pub(super) fn listed(&'static self, stencil: &StencilSpec) -> Listed {
        if stencil.members.is_empty() {
            return Listed::Own(stencil.masters().iter());
        }
        let resolved = self.listed.get_or_init(|| self.resolve_members());
        Listed::Members(resolved.get(stencil.id).map_or(&[][..], Vec::as_slice).iter())
    }

    /// The listings of the stencils that name their members, resolved once and **without a lookup or the index**: a listing, a search and Quick Shapes read
    /// descriptors, so the first listing that meets such a stencil (an available one is counted for More Shapes) must not look each member up or make the index of every master.
    ///
    /// A member is the master [`Catalogue::find_exact`] gives for its id: the first of the catalogue's masters in its order, else a hidden line end. One walk finds them all: the catalogue
    /// in its order, which stops at the master that is the last one named, and goes on to the hidden line ends only for an id no stencil defines. A member that nothing defines is left out.
    fn resolve_members(&self) -> HashMap<&'static str, Vec<&'static MasterSpec>> {
        let naming = || self.stencils.iter().filter(|s| !s.members.is_empty());
        let mut met: HashMap<&'static str, Option<&'static MasterSpec>> = HashMap::new();
        for member in naming().flat_map(|s| s.members.iter()) {
            met.entry(member.id).or_insert(None);
        }
        let mut left = met.len();
        for master in self.masters().chain(line_ends::MASTERS.iter()) {
            if left == 0 {
                break;
            }
            work::resolved();
            if let Some(slot @ None) = met.get_mut(master.id) {
                *slot = Some(master);
                left = left.saturating_sub(1);
            }
        }
        naming().map(|s| (s.id, s.members.iter().filter_map(|member| met.get(member.id).copied().flatten()).collect())).collect()
    }

    /// What differs for the master `master` in the stencil `stencil`, if the stencil names it as a member with a context: one read of a table made once, so that a listing of a stencil of many
    /// members costs a read for each.
    pub(super) fn context_of(&self, stencil: &str, master: &str) -> Option<&'static Context> {
        let contexts = self.contexts.get_or_init(|| {
            let members = self.stencils.iter().flat_map(|s| s.members.iter().map(move |m| (s.id, m)));
            members.filter_map(|(stencil, member)| member.context.map(|context| ((stencil, member.id), context))).collect()
        });
        // A map of `'static` keys is a map of keys that live as long as the question's.
        let contexts: &HashMap<(&str, &str), &'static Context> = contexts;
        contexts.get(&(stencil, master)).copied()
    }

    /// The group a drop of the master `master` places in its place, as a family declares it.
    pub(super) fn built_of(&self, master: &str) -> Option<&'static BuiltGroup> {
        self.families.iter().flat_map(|f| f.built.iter()).find(|(id, _)| *id == master).map(|(_, group)| *group)
    }

    /// What a family knows of the master of this identity.
    pub(super) fn catalog_of(&self, spec: &MasterSpec) -> Option<&'static Catalog> {
        self.known().catalog.get(&spec.identity).copied()
    }

    /// The finisher of the family that owns the master of this identity.
    pub(super) fn finisher_of(&self, spec: &MasterSpec) -> Option<ShapeChange> {
        self.known().finishers.get(&spec.identity).copied()
    }

    /// The search words of a master by its id: the family's, else the words of `keywords.rs`.
    pub(super) fn keywords(&self, master: &str) -> &'static str {
        let family = self.families.iter().map(|f| (f.keywords)(master)).find(|words| !words.is_empty());
        family.unwrap_or_else(|| keywords::of(master))
    }

    /// The aliases a search reads as words of the master `master` in the stencil `stencil`: the names held everywhere and in that stencil.
    pub(super) fn alias_words<'a>(&'static self, stencil: &'a str, master: &str) -> impl Iterator<Item = &'static str> + use<'a> {
        let words = self.words.get_or_init(|| {
            let mut words: Words = HashMap::new();
            for alias in aliases(self.families).filter(|a| a.searched) {
                words.entry(alias.master).or_default().push((alias.stencil, alias.key));
            }
            words
        });
        let held = words.get(master).map_or(&[][..], Vec::as_slice);
        held.iter().filter(move |(scope, _)| scope.is_none_or(|s| s == stencil)).map(|(_, key)| *key)
    }

    /// The one shipped stencil a family's title alias `key` names, compared as a master's name is; none for a title no family has or two stencils are given.
    pub(super) fn titled(&self, key: &str) -> Option<&'static StencilSpec> {
        let wanted = simple(key);
        let mut named = self.families.iter().flat_map(|f| f.stencil_aliases).filter(|(title, _)| is_simple(title, &wanted)).map(|(_, id)| *id);
        let first = named.next()?;
        if named.any(|other| other != first) {
            return None;
        }
        self.stencils.iter().find(|s| s.id == first)
    }

    /// The families of the catalogue.
    #[cfg(test)]
    pub(super) fn families(&self) -> &'static [&'static Family] {
        self.families
    }

    /// The id of the shipped stencil that holds the master of this `BaseID` or `UniqueID` ([`super::MasterSpec`]'s identities, compared whole, in upper case): the stencil that defines it.
    /// One table, made once.
    pub(super) fn stencil_of_identity(&self, guid: &str) -> Option<&'static str> {
        let table = self.guids.get_or_init(|| {
            let mut table = HashMap::new();
            for stencil in self.stencils {
                for master in stencil.masters() {
                    // The first stencil that holds a master names it, which is the stencil it is in when it is in one only.
                    for guid in master.identities() {
                        table.entry(guid.to_ascii_uppercase()).or_insert(stencil.id);
                    }
                }
            }
            table
        });
        table.get(guid).copied()
    }
}

/// The catalogue the calling thread's commands read.
pub(super) fn current() -> &'static Catalogue {
    // A test may have this thread read a synthetic catalogue of thousands of masters (`synthetic`, only in `test-support` builds).
    #[cfg(feature = "test-support")]
    if let Some(installed) = super::synthetic::installed() {
        return installed;
    }
    shipped()
}

/// The catalogue of the stencils DiaCraft ships.
fn shipped() -> &'static Catalogue {
    static SHIPPED: LazyLock<Catalogue> = LazyLock::new(|| Catalogue::with_families(super::shipped_stencils(), FAMILIES));
    &SHIPPED
}

#[cfg(test)]
mod tests;
