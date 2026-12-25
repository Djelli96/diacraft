//! The words of links looked for in a stretch of the new text: each goes to the same one of their places that it was at in the old text, when both stretches hold them equally often.
//!
//! The links of one length are looked for in one walk of both stretches, by a hash that moves on by a character at a time, so a walk costs the characters and not the links. A hash that two words
//! share is told apart by the words themselves, compared once for each link.

use std::collections::{BTreeMap, HashMap};

use super::super::MEMORY_WORDS;
use super::place::joins;

/// The most lengths of words looked for in one change: the links of the others are not found. The lengths looked for are the shortest.
pub(super) const MOST_LENGTHS: usize = 64;

/// The most characters walked for one change, past the first walk: a text of millions of characters is walked fewer times.
const MOST_WALKED: usize = 1 << 26;

/// What each character is multiplied by for the place it has in the hash: any odd number whose bits are mixed.
const BASE: u64 = 0x9E37_79B9_7F4A_7C15;

/// The characters of a link that is looked for, in the old text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Wanted {
    pub(super) from: usize,
    pub(super) to: usize,
}

/// A stretch of a text: where it starts, its characters, and the ones that stand beside it.
struct Stretch<'a> {
    at: usize,
    text: &'a str,
    before: Option<char>,
    after: Option<char>,
}

/// Characters of a stretch that are as many as the words looked for.
struct Window<'a> {
    at: usize,
    words: &'a str,
    hash: u64,
    /// Whether it starts and ends where a word does.
    whole: (bool, bool),
}

/// How often the words of a key were met in each text, and the links by which of the old text's they are, each with its number and its words.
#[derive(Default)]
struct Met<'a> {
    old: usize,
    new: usize,
    links: HashMap<usize, (usize, &'a str, Option<usize>)>,
}

/// Words that some links have: their hash, and which ends must be the end of a word (an end of a link that stood inside a word may stand in one again).
type Key = (u64, bool, bool);

impl<'a> Stretch<'a> {
    /// The characters from `from` to before `to` of `text`.
    fn of(text: &'a str, (from, to): (usize, usize)) -> Stretch<'a> {
        let mut places = text.char_indices();
        let before = from.checked_sub(1).and_then(|at| places.nth(at)).map(|(_, c)| c);
        let rest = places.as_str();
        let end = rest.char_indices().nth(to.saturating_sub(from));
        let bytes = end.map_or(rest.len(), |(at, _)| at);
        Stretch { at: from, text: rest.get(..bytes).unwrap_or_default(), before, after: end.map(|(_, c)| c) }
    }

    /// Gives `each` every window of `length` characters of the stretch, in order.
    fn windows(&self, length: usize, mut each: impl FnMut(&Window<'a>)) {
        let mut lead = self.text.char_indices().map(|(at, c)| (at.saturating_add(c.len_utf8()), c));
        let (mut hash, mut top, mut last, mut end) = (0u64, 1u64, None, 0usize);
        for place in 0..length {
            let Some((to, c)) = lead.next() else { return };
            hash = pushed(hash, c);
            if place > 0 {
                top = top.wrapping_mul(BASE);
            }
            (last, end) = (Some(c), to);
        }
        let mut before = self.before;
        for (at, (start, first)) in self.text.char_indices().enumerate() {
            let next = lead.next();
            let whole = (!joins(before, Some(first)), !joins(last, next.map(|(_, c)| c).or(self.after)));
            each(&Window { at: self.at.saturating_add(at), words: self.text.get(start..end).unwrap_or_default(), hash, whole });
            let Some((to, c)) = next else { return };
            hash = pushed(hash.wrapping_sub(code(first).wrapping_mul(top)), c);
            (before, last, end) = (Some(first), Some(c), to);
        }
    }
}

/// Where each of `wanted` stands in the stretch `new.1` of the text `new.0`, by its words in the stretch `old.1` of the text `old.0`: `wanted` lie in it in order, none empty and none over another.
/// `steps` counts the characters walked. `Err` in words when there is no memory for the walk.
pub(super) fn find_words(
    old: (&str, (usize, usize)),
    new: (&str, (usize, usize)),
    wanted: &[Wanted],
    steps: &mut u64,
) -> Result<Vec<Option<usize>>, &'static str> {
    let mut out: Vec<Option<usize>> = Vec::new();
    out.try_reserve_exact(wanted.len()).map_err(|_| MEMORY_WORDS)?;
    out.resize(wanted.len(), None);
    let mut lengths: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (link, at) in wanted.iter().enumerate() {
        lengths.entry(at.to.saturating_sub(at.from)).or_default().push(link);
    }
    // (The old stretch is walked twice: for the words, then for how often each is there.)
    let walk = old.1.1.saturating_sub(old.1.0).saturating_mul(2).saturating_add(new.1.1.saturating_sub(new.1.0));
    let (old, new) = (Stretch::of(old.0, old.1), Stretch::of(new.0, new.1));
    let most = (MOST_WALKED / walk.max(1)).clamp(1, MOST_LENGTHS);
    for (length, links) in lengths.into_iter().filter(|(length, _)| *length > 0).take(most) {
        *steps = steps.saturating_add(walk as u64);
        find_length((&old, &new), length, (wanted, &links), &mut out)?;
    }
    Ok(out)
}

/// [`find_words`] of the links `links` of `wanted`, whose words are `length` characters each.
fn find_length(
    (old, new): (&Stretch<'_>, &Stretch<'_>),
    length: usize,
    (wanted, links): (&[Wanted], &[usize]),
    out: &mut [Option<usize>],
) -> Result<(), &'static str> {
    // The words of each link are met first where it stands, which tells their hash and whether its ends are ends of words.
    let mut met: HashMap<Key, Met<'_>> = HashMap::new();
    met.try_reserve(links.len()).map_err(|_| MEMORY_WORDS)?;
    let mut ends: Vec<(bool, bool)> = Vec::new();
    let mut keys: HashMap<usize, (usize, Key)> = HashMap::new();
    keys.try_reserve(links.len()).map_err(|_| MEMORY_WORDS)?;
    let mut next = links.iter().filter_map(|link| wanted.get(*link).map(|at| (*link, at.from))).peekable();
    old.windows(length, |window| {
        if let Some((link, _)) = next.next_if(|(_, from)| *from == window.at) {
            let key = (window.hash, window.whole.0, window.whole.1);
            met.entry(key).or_default();
            keys.insert(window.at, (link, key));
            if !ends.contains(&window.whole) {
                ends.push(window.whole);
            }
        }
    });
    // (At most four pairs of ends.)
    let fits = |window: &Window<'_>, ends: &(bool, bool)| (!ends.0 || window.whole.0) && (!ends.1 || window.whole.1);
    old.windows(length, |window| {
        for pair in ends.iter().filter(|pair| fits(window, pair)) {
            let key = (window.hash, pair.0, pair.1);
            let Some(met) = met.get_mut(&key) else { continue };
            met.old = met.old.saturating_add(1);
            if let Some((link, _)) = keys.get(&window.at).filter(|(_, of)| *of == key) {
                met.links.insert(met.old, (*link, window.words, None));
            }
        }
    });
    new.windows(length, |window| {
        for pair in ends.iter().filter(|pair| fits(window, pair)) {
            let Some(met) = met.get_mut(&(window.hash, pair.0, pair.1)) else { continue };
            met.new = met.new.saturating_add(1);
            if let Some((_, words, place)) = met.links.get_mut(&met.new)
                && *words == window.words
            {
                *place = Some(window.at);
            }
        }
    });
    for met in met.into_values().filter(|met| met.old == met.new) {
        for (link, _, place) in met.links.into_values() {
            if let Some(slot) = out.get_mut(link) {
                *slot = place;
            }
        }
    }
    Ok(())
}

/// The hash of a window with the character `c` put after it.
fn pushed(hash: u64, c: char) -> u64 {
    hash.wrapping_mul(BASE).wrapping_add(code(c))
}

/// The number a character is in a hash: none is 0.
fn code(c: char) -> u64 {
    u64::from(u32::from(c)).saturating_add(1)
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/paragraphs/zero/links/words/tests.rs"]
mod tests;
