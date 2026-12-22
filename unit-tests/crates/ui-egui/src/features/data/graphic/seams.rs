impl DataGraphicsState {
    /// How many pictures are kept.
    pub fn pictures_kept(&self) -> usize {
        self.pictures.len()
            + self.styles.values().filter(|m| matches!(m, Made::Picture(_))).count()
            + self.graphics.values().filter(|m| matches!(m, Made::Picture(_))).count()
    }

    /// How many styles have been tried for the gallery.
    pub fn styles_tried(&self) -> usize {
        self.styles.len()
    }
}
