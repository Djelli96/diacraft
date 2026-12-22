}

impl Sink for Comparing<'_> {
    fn put(&mut self, bytes: &[u8]) {
        match self.rest.strip_prefix(bytes) {
            Some(rest) if self.same => self.rest = rest,
            _ => self.same = false,
        }
    }

    fn done(&self) -> bool {
        !self.same
    }
}

