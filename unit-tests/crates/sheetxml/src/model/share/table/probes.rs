        self.slots.len()
    }

    /// How many chunks the streams are in.
        self.chunks.len()
    }

    /// The bytes the chunks have room for, and the bytes of streams they hold.
        (self.chunks.iter().map(Vec::capacity).sum(), self.chunks.iter().map(Vec::len).sum())
    }

    /// How many entries hold the copy of their unit.
