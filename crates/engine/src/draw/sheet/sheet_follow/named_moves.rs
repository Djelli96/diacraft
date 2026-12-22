
/// The named rows of a section whose number is their place that take another place: by the row's name and by its old place.
#[derive(Clone, Debug, Default)]
    pub by_name: HashMap<Arc<str>, Fate>,
    pub by_place: HashMap<u32, Fate>,
}

impl NamedMoves {
    /// Whether no named row takes another place.
