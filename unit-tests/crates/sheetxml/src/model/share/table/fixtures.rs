        let made = Made { items: entry.items, unknown: entry.unknown, value: entry.value };
        self.put_with(key, entry.stream.len(), made, |chunk| chunk.extend_from_slice(&entry.stream))
    }
