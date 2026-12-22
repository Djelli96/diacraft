
impl CutCopy {
    /// How many shapes are on the clipboard, not counting their members.
    pub(crate) fn len(&self) -> usize {
        self.0.clipboard.len()
    }

    pub(crate) fn into_clipboard(self) -> Clipboard {
        self.0.clipboard
    }
}

