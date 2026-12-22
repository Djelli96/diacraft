    /// About how many bytes the two tables and their keys take: a table holds its entries and a byte of control for each, in room for eight sevenths of its capacity (the standard
    /// library's), and a key holds its own text.
        let table = |entry: usize, room: usize| (room.saturating_mul(8) / 7).saturating_mul(entry + 1);
        let text = self.keys.keys().map(|k| k.len()).fold(0_usize, usize::saturating_add);
        table(size_of::<(&str, &MasterSpec)>(), self.ids.capacity())
            .saturating_add(table(size_of::<(Box<str>, &MasterSpec)>(), self.keys.capacity()))
            .saturating_add(text)
    }
}

