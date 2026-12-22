    /// Draws pages with `make`'s drawer on the calling thread, at once, in place of the renderer on a thread of its own. For tests,
    /// which then see a picture in the frame that asked for it.
        self.ui.theme_preview.make_inline();
        // The sheets of the Print view are drawn the same way, and a print is laid out in the bundled faces alone.
    /// Gives the window `clock` to read the time from, in place of the machine's: a test's clock stands still until the test advances it, so that the window's
    /// timed work (a picture drawn again at rest, a drawing that failed asked for again, an edit's outline kept while the picture catches up, the seconds a
    /// file takes) happens when the test lets time pass and not when the machine happens to be slow (`clock.rs`).
        self.clock = clock;
        self
    }

    /// Gives the window `source` to read the locale of dates from, in place of the system's: a test says the region it wants, whatever the machine's is.
    #[must_use]
    /// The roots the control channel is kept to, if any.
    pub fn automation_roots(&self) -> Option<&Arc<AutomationRoots>> {
        self.automation_roots.as_ref()
    }

    /// How long a `ui.screenshot` waits for a frame to be presented before it is an error.
    pub fn with_screenshot_timeout(mut self, timeout: Duration) -> DiacraftApp {
        self.screenshot_timeout = timeout;
        self
    }

        self
    }

    /// Makes the index of a page's shapes and the targets of a drag ready by `reader` instead of on a thread of the window's own (`snap_reader.rs`): a test runs it inline,
    /// so that a drag's first query finds the page ready, or holds the thread back with a hook of its own.
    pub fn snap_reader_is_set(&self) -> bool {
        self.ui.edit.reader_given()
    }

    /// Watches the scan of the machine's faces `fonts` without drawing in them: while it goes the window asks for a frame every tenth of a second, so that the
    /// face the Font box names (the default of the database once it is found, `Ubuntu` before) is read again when it ends. `with_fonts` does this as well.
        self.ui.format.shared = Some(fonts);
        self
    }

    /// Draws the pictures of a theme preview with `make`'s drawer on a thread of its own, and makes its copies on a thread of their own. For tests that want the window to go on while a
    /// preview is made.
        self
    }

    /// Makes the copies of a preview on a thread of their own that waits for `hold` to open before it makes one: a test says when a preview is made.
        self.ui.theme_preview.set_hold(hold);
        self
    }

    /// Draws pages with `make`'s drawer on a thread of its own.
        self
    }

    /// Whether the scan for the Font box's families is going and has not answered yet.
    pub fn fonts_scanning(&self) -> bool {
        self.ui.format.fonts.scanning()
    }

    /// How many frames have been drawn.
    pub fn frames(&self) -> u64 {
        self.frames
    }

    /// How many panics the window's own guard caught, in a frame or a control request. The engine counts
    /// How many input events from the control channel wait to be handed to egui.
    pub fn pending_input(&self) -> usize {
        self.synthetic.len()
    }
