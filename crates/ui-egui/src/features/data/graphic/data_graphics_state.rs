
/// What the window keeps of the gallery.
#[derive(Default)]
    /// The data graphic a Yes or No question is about to delete, and how many shapes have it.
    pub(crate) asking_delete: Option<(String, usize)>,
}


impl std::fmt::Debug for DataGraphicsState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DataGraphicsState")
            .field("designs", &self.pictures.len())
            .field("styles", &self.styles.len())
            .field("graphics", &self.graphics.len())
            .field("picked", &self.picked)
            .finish()
    }
}

