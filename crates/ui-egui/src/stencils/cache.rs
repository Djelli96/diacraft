//! What the window keeps of the tiles it has drawn: the figures read from masters' outlines, and the textures of their icons. A catalogue of thousands of masters is looked at
//! a few dozen tiles at a time, and what was drawn long ago is given up and drawn again when it comes back into view, so that **what the window holds does not grow with what has been looked
//! at**: a number of entries and a number of bytes, each with a cap.
//!
//! The one looked at longest ago goes first, and what is on view is looked at in every frame. The caps hold a view of the largest figures and icons with room to spare (a test says so), so
//! what is on view stays and is not read again for each frame.

use std::collections::HashMap;
use std::sync::Arc;

use super::Figure;

/// The most figures of masters' outlines the window keeps, and the most bytes of their points and triangles. A figure is at most 20,000 points (`stencils::MAX_TILE_POINTS`).
pub const MAX_FIGURES: usize = 1_024;
pub const MAX_FIGURE_BYTES: usize = 128 * 1024 * 1024;
/// The most icon textures the window keeps, and the most bytes of their pixels. An icon is at most 256 pixels a side (`icon_image::MAX_SIDE`).
pub const MAX_ICONS: usize = 512;
pub const MAX_ICON_PIXEL_BYTES: usize = 64 * 1024 * 1024;

struct Slot<V> {
    value: V,
    bytes: usize,
    /// The clock when it was last put or looked at.
    used: u64,
}

/// The figures the window keeps, `None` for a master that could give none.
pub type Figures = Kept<Option<Arc<Figure>>, MAX_FIGURES, MAX_FIGURE_BYTES>;
/// The icon textures the window keeps, `None` for an icon the window does not read.
pub type Icons = Kept<Option<egui::TextureHandle>, MAX_ICONS, MAX_ICON_PIXEL_BYTES>;

/// At most `ENTRIES` values of at most `BYTES` bytes in all, the one looked at longest ago given up first.
pub struct Kept<V, const ENTRIES: usize, const BYTES: usize> {
    held: HashMap<String, Slot<V>>,
    clock: u64,
    bytes: usize,
}

impl<V, const ENTRIES: usize, const BYTES: usize> Default for Kept<V, ENTRIES, BYTES> {
    fn default() -> Self {
        Kept { held: HashMap::new(), clock: 0, bytes: 0 }
    }
}

impl<V, const ENTRIES: usize, const BYTES: usize> Kept<V, ENTRIES, BYTES> {
    /// Whether `key` is held. It is not looked at by this.
    pub fn contains_key(&self, key: &str) -> bool {
        self.held.contains_key(key)
    }

    /// The value of `key`, if it is held, without counting it as looked at.
    pub fn peek(&self, key: &str) -> Option<&V> {
        self.held.get(key).map(|slot| &slot.value)
    }

    /// The value of `key`, if it is held, which is now the last one looked at.
    pub fn get(&mut self, key: &str) -> Option<&V> {
        let now = self.tick();
        self.held.get_mut(key).map(|slot| {
            slot.used = now;
            &slot.value
        })
    }

    /// Keeps `value`, which takes `bytes` bytes, under `key`, giving up what was looked at longest ago where a cap would be passed. A value past the cap of bytes by itself is not kept.
    pub fn insert(&mut self, key: String, value: V, bytes: usize) {
        if let Some(old) = self.held.remove(&key) {
            self.bytes = self.bytes.saturating_sub(old.bytes);
        }
        if bytes > BYTES {
            return;
        }
        if self.held.len() >= ENTRIES || self.bytes.saturating_add(bytes) > BYTES {
            // Room for a quarter more than is asked for, so that the values are not sorted for each one that comes.
            self.give_up(ENTRIES.saturating_sub(ENTRIES / 4 + 1), BYTES.saturating_sub(BYTES / 4).min(BYTES - bytes));
        }
        let used = self.tick();
        self.bytes = self.bytes.saturating_add(bytes);
        self.held.insert(key, Slot { value, bytes, used });
    }

    /// Gives up what was looked at longest ago until at most `entries` values of at most `bytes` bytes are left.
    fn give_up(&mut self, entries: usize, bytes: usize) {
        let mut by_age: Vec<(u64, String)> = self.held.iter().map(|(key, slot)| (slot.used, key.clone())).collect();
        by_age.sort_unstable_by_key(|(used, _)| *used);
        for (_, key) in by_age {
            if self.held.len() <= entries && self.bytes <= bytes {
                break;
            }
            if let Some(gone) = self.held.remove(&key) {
                self.bytes = self.bytes.saturating_sub(gone.bytes);
            }
        }
    }

    /// Gives up every value whose key `keep` says no to.
    pub fn retain(&mut self, mut keep: impl FnMut(&str) -> bool) {
        let mut freed = 0_usize;
        self.held.retain(|key, slot| {
            let kept = keep(key);
            if !kept {
                freed = freed.saturating_add(slot.bytes);
            }
            kept
        });
        self.bytes = self.bytes.saturating_sub(freed);
    }

    pub fn clear(&mut self) {
        self.held.clear();
        self.bytes = 0;
    }

    /// How many values are held.
    pub fn len(&self) -> usize {
        self.held.len()
    }

    pub fn is_empty(&self) -> bool {
        self.held.is_empty()
    }

    /// The bytes the held values were said to take.
    pub fn bytes(&self) -> usize {
        self.bytes
    }

    fn tick(&mut self) -> u64 {
        self.clock = self.clock.saturating_add(1);
        self.clock
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type Small = Kept<u32, 8, 100>;

    fn keys(k: &Small) -> Vec<String> {
        let mut keys: Vec<String> = k.held.keys().cloned().collect();
        keys.sort();
        keys
    }

    #[test]
    fn it_holds_at_most_its_entries_and_gives_up_the_ones_looked_at_longest_ago() {
        let mut k = Small::default();
        for i in 0..8 {
            k.insert(format!("k{i}"), i, 1);
        }
        assert_eq!(k.len(), 8);
        // The first is looked at, so it is no longer the oldest.
        assert_eq!(k.get("k0"), Some(&0));
        k.insert("k8".to_owned(), 8, 1);
        assert!(k.len() <= 8, "{}", k.len());
        assert_eq!(keys(&k), ["k0", "k4", "k5", "k6", "k7", "k8"], "the three oldest went, and room is left for more");
        assert_eq!(k.bytes(), 6);
    }

    #[test]
    fn it_holds_at_most_its_bytes() {
        let mut k = Small::default();
        k.insert("a".to_owned(), 1, 40);
        k.insert("b".to_owned(), 2, 40);
        k.insert("c".to_owned(), 3, 40);
        assert!(k.bytes() <= 100, "{}", k.bytes());
        assert_eq!(keys(&k), ["b", "c"]);
        k.insert("d".to_owned(), 4, 101);
        assert!(!k.contains_key("d"), "a value past the cap by itself is not kept");
        k.insert("e".to_owned(), 5, 100);
        assert_eq!((keys(&k), k.bytes()), (vec!["e".to_owned()], 100));
    }

    #[test]
    fn a_view_of_the_largest_figures_and_icons_is_held_whole() {
        // More tiles than a view holds: a pane at its widest and a screen at its tallest come to about a hundred.
        const VIEW: usize = 120;
        let figure = super::super::MAX_TILE_POINTS * (size_of::<crate::edit::geom::P>() + size_of::<[usize; 3]>());
        let icon = crate::icon_image::MAX_SIDE * crate::icon_image::MAX_SIDE * 4;
        // Giving up leaves three quarters of a cap.
        assert!(VIEW * figure <= MAX_FIGURE_BYTES / 4 * 3, "{figure}");
        assert!(VIEW * icon <= MAX_ICON_PIXEL_BYTES / 4 * 3, "{icon}");
        const { assert!(VIEW < MAX_FIGURES / 4 * 3 && VIEW < MAX_ICONS / 4 * 3) };
    }

    #[test]
    fn a_key_put_again_replaces_its_value_and_its_bytes() {
        let mut k = Small::default();
        k.insert("a".to_owned(), 1, 60);
        k.insert("a".to_owned(), 2, 30);
        assert_eq!((k.len(), k.bytes(), k.peek("a")), (1, 30, Some(&2)));
    }

    #[test]
    fn what_is_retained_and_cleared_gives_back_its_bytes() {
        let mut k = Small::default();
        k.insert("file-1\u{1}2".to_owned(), 1, 10);
        k.insert("rectangle".to_owned(), 2, 20);
        k.retain(|key| !key.contains('\u{1}'));
        assert_eq!((k.len(), k.bytes()), (1, 20));
        k.clear();
        assert_eq!((k.len(), k.bytes(), k.is_empty()), (0, 0, true));
    }

    #[test]
    fn the_order_of_a_long_run_keeps_the_latest_and_never_passes_a_cap() {
        let mut k = Small::default();
        for i in 0..1_000_u32 {
            k.insert(format!("k{i}"), i, 1 + (i as usize) % 30);
            assert!(k.len() <= 8 && k.bytes() <= 100, "{i}: {} {}", k.len(), k.bytes());
            assert_eq!(k.peek(&format!("k{i}")), Some(&i), "the one put last is held");
        }
        assert_eq!(k.bytes(), k.held.values().map(|s| s.bytes).sum::<usize>());
    }
}
