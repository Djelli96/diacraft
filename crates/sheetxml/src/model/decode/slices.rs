}

impl<'a> PartSource for Slices<'a> {
    type Tree = &'a El;

    fn page(&mut self, index: usize, _name: &str) -> Result<&'a El, CodecError> {
        self.pages.get(index).copied().ok_or_else(|| CodecError::malformed("document", "the lists name other parts than were given"))
    }

    fn master(&mut self, index: usize, _name: &str) -> Result<&'a El, CodecError> {
        self.masters.get(index).copied().ok_or_else(|| CodecError::malformed("document", "the lists name other parts than were given"))
    }

    fn counts(&self) -> Option<(usize, usize)> {
        Some((self.pages.len(), self.masters.len()))
    }
}

