
/// What a level of shapes is listed for: the places of its names, and the places of the shapes that have none and are instances of a master, by the master's stem and the
/// shape's own `ID`.
#[derive(Default)]
pub(crate) struct PeerLevel {
}

/// The shapes of one level by name: `NameU` first, then `Name`; the places with each name.
pub(crate) type PeerNames = HashMap<Arc<str>, Places>;

impl PeerLevel {
    /// The place of the first shape of this level with the name, or the one of that name whose `ID` is `id`.
    pub(crate) fn named(&self, level: &ShapeList, name: &str, id: Option<u32>) -> Option<u32> {
        self.names.get(name)?.pick(level, id)
    }

    /// The place of the instance with no name of its own, of a master whose stem is `stem`, whose `ID` is `id`: the first one at the level.
    pub(crate) fn nameless(&self, stem: &str, id: u32) -> Option<u32> {
        self.nameless.get(stem)?.get(&id).copied()
    }
}
