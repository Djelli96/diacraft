impl Packed {
    /// The method the entry is written with.
    pub fn method(&self) -> Method {
        match self.body {
            PackedBody::Stored => Method::Stored,
            PackedBody::Deflated(_) => Method::Deflated,
        }
    }
}

