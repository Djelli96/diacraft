
/// What the document part of a package says that every other part of it is read against: the record of each blob. Made once of the lists, and given to every
}

impl PartContext {
    /// The context of a package whose document part lists `lists`.
    #[must_use]
    pub fn new(lists: &PartLists) -> PartContext {
        PartContext { records: Arc::new(lists.blobs.iter().map(|r| (r.id.0, r.clone())).collect()) }
    }
