    /// The insertion bars that are up: a tile's, or those of the shapes being moved. What the tests read.
    pub fn list_places(&self) -> Vec<ListPlace> {
        if let Some(tile) = self.ui.edit.tile_landing.as_ref() {
            return tile.place().into_iter().collect();
        }
        self.ui.edit.gesture.as_ref().filter(|g| g.active).map(|g| g.landing.places.clone()).unwrap_or_default()
    }
/// How many times the engine was asked where a dragged shape would join, on this thread: what a test holds a drag to.
pub fn queries() -> u64 {
}

/// Starts [`queries`] again.
pub fn reset_queries() {
    QUERIES.with(|q| q.set(0));
}

