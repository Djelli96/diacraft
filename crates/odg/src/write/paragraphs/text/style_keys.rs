
/// The styles of one family that a part holds, by their attributes: the canonical key of a style to its place among the part's definitions. It reads as the map it holds
/// (`get`, `contains_key`, `len`), and **drops keys by one way only, [`StyleKeys::retain`], a walk of every key that counts the keys it goes over**. A save
#[derive(Default)]
pub(crate) struct StyleKeys {
    keys: HashMap<String, usize>,
    /// The keys the walks of [`StyleKeys::retain`] have gone over, in all.
        StyleKeys { keys, walked: 0 }
    }

    /// Keeps the keys `keep` says yes to, and counts every key it asks about: the cost of the walk, whatever it keeps.
    #[cfg_attr(not(test), expect(dead_code, reason = "nothing walks the index; a walk that is put back is counted here"))]
        self.walked = self.walked.saturating_add(self.keys.len() as u64);
        self.keys.retain(|key, place| keep(key, place));
    }
}

impl std::ops::Deref for StyleKeys {
    type Target = HashMap<String, usize>;

    fn deref(&self) -> &HashMap<String, usize> {
        &self.keys
    }
}

