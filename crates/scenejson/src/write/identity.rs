//! The ids and seeds of a scene's elements: those kept from the scene a drawing was opened from, and new ones.
use std::collections::{HashMap, HashSet};

use diacraft_doc::splitmix64;

use super::Draft;

/// The letters of an id, as the source editor makes them.
const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_-";
const ID_LETTERS: usize = 21;
/// The largest seed, and the largest `versionNonce`.
const MOST: u64 = (1 << 31) - 1;

/// Where the new ids and seeds of a shape's elements are drawn from: one series for each shape of each page, the same at every save.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Stream(u64);
impl Stream {
    /// The series of shape `shape` of page `page`.
    pub fn of(page: u32, shape: u32) -> Stream {
        Stream((u64::from(page) << 32) | u64::from(shape))
    }
}

/// A group of a [`super::Writer`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Group(pub(super) usize);

/// What a drawing kept of the element a shape was opened from, as its rows hold it: not checked yet.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Kept {
    pub id: Option<String>,
    pub seed: Option<f64>,
}

/// How an element is known in its scene.
pub(super) struct Known {
    pub id: String,
    pub seed: u64,
    pub nonce: u64,
}
pub(super) struct Named {
    pub elements: Vec<Known>,
    pub groups: Vec<String>,
}

/// The seed `n` gives: from 1, as the source editor's hand-drawn look has none for 0.
pub(super) fn seed(n: u64) -> u64 {
    n % MOST + 1
}
/// The seed a drawing kept, when it is one the source editor could have written.
pub(super) fn kept_seed(seed: f64) -> Option<u64> {
    // The range first: the fraction of an infinity is no number.
    ((1.0..=MOST as f64).contains(&seed) && seed.fract() == 0.).then_some(seed as u64)
}

/// The series of every shape, each going on where it was left: two shapes of one number, as instances of a master repeat the numbers of its members, take one after the other.
struct Streams(HashMap<Stream, u64>);
impl Streams {
    fn draw(&mut self, stream: Stream) -> u64 {
        let at = self.0.entry(stream).or_insert_with(|| splitmix64(stream.0));
        let drawn = splitmix64(*at);
        *at = at.wrapping_add(1);
        drawn
    }
    fn id(&mut self, stream: Stream) -> String {
        let mut id = String::with_capacity(ID_LETTERS);
        while id.len() < ID_LETTERS {
            let mut bits = self.draw(stream);
            for _ in 0..10 {
                let letter = LETTERS.get((bits & 63) as usize).copied().unwrap_or(b'A');
                if id.len() < ID_LETTERS {
                    id.push(char::from(letter));
                }
                bits >>= 6;
            }
        }
        id
    }
    /// The next id of the series that is not among `taken`, which then holds it.
    fn new_id(&mut self, stream: Stream, taken: &mut HashSet<String>) -> String {
        loop {
            let id = self.id(stream);
            if taken.insert(id.clone()) {
                return id;
            }
        }
    }
}

/// Every element and group named. A kept id of 1 to `most` bytes is given back to the first element in the order of the array that holds it. Every such id is known before a new one is drawn: a
/// new shape can draw the very id that an earlier save gave another shape, since both come from the same series.
pub(super) fn name(drafts: &[Draft], groups: &[Stream], most: usize) -> Named {
    let mut taken = HashSet::new();
    let kept: Vec<Option<&String>> = drafts
        .iter()
        .map(|draft| draft.kept.id.as_ref().filter(|id| (1..=most).contains(&id.len())).filter(|id| taken.insert((*id).clone())))
        .collect();
    let mut streams = Streams(HashMap::new());
    let elements = drafts
        .iter()
        .zip(kept)
        .map(|(draft, kept)| {
            let id = kept.cloned().unwrap_or_else(|| streams.new_id(draft.stream, &mut taken));
            let fresh = seed(streams.draw(draft.stream));
            let nonce = streams.draw(draft.stream) % (MOST + 1);
            Known { id, seed: draft.kept.seed.and_then(kept_seed).unwrap_or(fresh), nonce }
        })
        .collect();
    let groups = groups.iter().map(|stream| streams.new_id(*stream, &mut taken)).collect();
    Named { elements, groups }
}

#[cfg(kani)]
mod kani_proofs;
