    /// Where the tile being dragged would land, if it is over the page: the place of the new shape's middle in paper inches, as the ghost is drawn (and the
    /// release drops it), for the tests. `None` with no tile dragged, or one off the page.
    pub fn tile_preview(&self) -> Option<P> {
        self.ui.edit.tile_landing.as_ref().map(|t| t.landing.1)
    }

    /// The screen rectangle the ghost of the tile being dragged was drawn at in the last frame, for the tests. `None` with no tile dragged.
    pub fn tile_ghost_rect(&self) -> Option<Rect> {
        self.ui.edit.tile_ghost
    }
