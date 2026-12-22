impl SamplePageState {
    /// How many samples have had their picture drawn (or found that it cannot be).
    pub fn pictures_kept(&self) -> usize {
        self.pictures.len()
    }
}

