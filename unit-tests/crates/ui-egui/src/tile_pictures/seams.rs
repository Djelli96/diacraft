use std::hash::Hash;

use super::TilePictures;

impl<K: Hash + Eq, V> TilePictures<K, V> {
    /// The pictures kept, of every key.
    pub(crate) fn values(&self) -> impl Iterator<Item = &V> {
        self.kept.values()
    }
}
