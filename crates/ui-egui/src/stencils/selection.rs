//! The masters selected in the Shapes window's gallery, and how the keyboard moves among its tiles (to
//! -15). Pure: the window draws the tiles and hands this their places.
//!
//! A master is named by its key (`MasterInfo::key`). The selection keeps the order the masters were chosen in, which is the order Ctrl+Enter
//! inserts them.

/// The masters selected, in the order chosen, and the one the keyboard is on.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Selection {
    keys: Vec<String>,
}

impl Selection {
    /// The selected masters' keys, in the order chosen.
    pub fn keys(&self) -> &[String] {
        &self.keys
    }

    pub fn contains(&self, key: &str) -> bool {
        self.keys.iter().any(|k| k == key)
    }

    /// A click on the tile of `key`: alone selected; with Ctrl, added, or taken out if it was selected; with Shift, added and no other
    /// (a range was not seen).
    pub fn click(&mut self, key: &str, ctrl: bool, shift: bool) {
        if ctrl {
            self.toggle(key);
        } else if shift {
            self.add(key);
        } else {
            self.only(key);
        }
    }

    /// The master `key` alone.
    pub fn only(&mut self, key: &str) {
        self.keys.clear();
        self.keys.push(key.to_owned());
    }

    /// Adds `key` unless it is selected.
    pub fn add(&mut self, key: &str) {
        if !self.contains(key) {
            self.keys.push(key.to_owned());
        }
    }

    /// Selects `key`, or takes it out when it is selected.
    pub fn toggle(&mut self, key: &str) {
        if self.contains(key) {
            self.keys.retain(|k| k != key);
        } else {
            self.keys.push(key.to_owned());
        }
    }

    /// Every master of `keys`, in their order.
    pub fn all(&mut self, keys: impl IntoIterator<Item = String>) {
        self.keys = keys.into_iter().collect();
    }

    pub fn clear(&mut self) {
        self.keys.clear();
    }

    /// Keeps the selected masters that are among `listed`.
    pub fn retain_listed(&mut self, listed: &std::collections::HashSet<String>) {
        self.keys.retain(|k| listed.contains(k));
    }
}

}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    fn grid() -> Grid {
        assert_eq!(
            (go("g", Move::Down), go("j", Move::Down), go("a", Move::Up), go("k", Move::Down)),
            ("j".into(), "l".into(), "a".into(), "k".into())
        );
}
