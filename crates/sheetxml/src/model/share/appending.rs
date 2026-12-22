
/// A stream made at the end of a vector that has the room for it (a chunk of a table).

impl Sink for Appending<'_> {
    fn put(&mut self, bytes: &[u8]) {
        self.0.extend_from_slice(bytes);
    }
}

