/// What the pane keeps between frames.
#[derive(Default)]
}

impl AccessState {
    /// A new frame: the pane has not been drawn in it yet.
    pub(crate) fn next_frame(&mut self) {
        self.shown = false;
    }
}

