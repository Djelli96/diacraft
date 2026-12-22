/// The records a reader keeps of a style's entry, by what they are looked up by: the properties (the first of a key, and only one ODF 1.4 refuses), the names given, and the widths by the list
/// style and the level (the first of each).
#[derive(Debug, Default)]
pub(crate) struct Index {
}

impl Index {
    /// Keeps a property left out, when it is one ODF 1.4 refuses and the first of its key.
    pub(crate) fn dropped(&mut self, key: String, value: String) {
        if refused_property(&key) && self.keys.insert(key.clone()) {
            self.dropped.push((key, value));
        }
    }

    /// Keeps a name given.
    pub(crate) fn named(&mut self, name: String) {
        self.lists.insert(name.clone());
        self.named.insert(name);
    }

    /// Keeps a width brought to 0 (the first of its list style and level).
    pub(crate) fn label(&mut self, list: String, level: String, width: String) {
        self.lists.insert(list.clone());
        self.labels.entry((list, level)).or_insert(width);
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.dropped.is_empty() && self.named.is_empty() && self.labels.is_empty()
    }
}

