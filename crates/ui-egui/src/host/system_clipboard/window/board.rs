/// What a window holds of its system clipboard.
#[derive(Default)]
pub(crate) struct Board {
    /// A drawing among pasted files, offered to be opened (`paste_offer.rs`).
    pub offered: Option<Offered>,
    /// The Paste Special dialog, while it is open (`paste_special.rs`).
    /// Whether the window system's clipboard keys arrive as keys.
    pub raw_keys: bool,
    /// The system whose clipboard formats a copy offers, in its order: this one's unless a test names another (`DiacraftApp::with_copy_platform`).
    pub copy_platform: Option<Platform>,
    /// A paste the page raised this frame (the browser's paste event): taken by the frame's clipboard events, and dropped at its end.
    pub page_paste: bool,
    /// The window's context, as the last frame had it: what a host's wake asks a frame of.
}

impl Board {
    /// Whether a paste's read of the system clipboard is still waiting for its answer.
    pub(crate) fn waits_for_a_read(&self) -> bool {
        self.reading.is_some() || self.one.is_some()
    }
}

