    /// How many key presses are taken.
    pub fn count(&self) -> usize {
        self.taken.len()
    }
}

/// Every key press a command of the window has on `os` (`web` adds the keys of the browser version).
pub fn bound_keys(os: OperatingSystem, web: bool) -> Vec<KeyboardShortcut> {
    shortcuts_for(os, web).into_iter().map(|b| b.shortcut).collect()
}
