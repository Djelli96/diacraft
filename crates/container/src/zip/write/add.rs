    pub name: &'a str,
    pub data: &'a [u8],
    pub how: Pack,
}

impl Add<'_> {
    /// The bytes that the compression of this entry may hold while it is in flight, charged before it is given to a worker: none for an entry that is stored (its checksum is all
        match self.how {
            Pack::Stored => 0,
            _ => self.data.len().saturating_add(self.data.len() / 8).saturating_add(COMPRESSOR_BYTES),
        }
    }
}

