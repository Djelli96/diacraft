
/// What the section keeps between frames: the last reading and for what, and whether it was drawn in the frame.
#[derive(Default)]
}

impl AltCache {
    /// A new frame: the section has not been drawn in it yet.
    pub(crate) fn next_frame(&mut self) {
        self.shown = false;
    }

    /// The reading the section last drew, while it was on the screen.
    pub(crate) fn view_shown(&self) -> Option<&AltView> {
        self.view.as_deref().filter(|_| self.shown)
    }
}

