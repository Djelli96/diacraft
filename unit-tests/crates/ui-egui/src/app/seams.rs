    /// Runs `probe` inside the panic guard at the start of every frame and control request. For tests.
    pub fn with_probe(mut self, probe: impl FnMut(Stage<'_>) + 'static) -> DiacraftApp {
        self.probe = RefCell::new(Some(Box::new(probe)));
        self
    }
