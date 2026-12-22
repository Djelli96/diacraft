/// What one part the pages do not hold (a style, a master) has in the listing, with the allocation it was made for.
#[derive(Debug)]
        Part { part: Arc::clone(part), sheets: Vec::new(), bytes: 0 }
    }

    /// Lists `sheet` with what it names, charged to the commit's memory. `false` when the memory ran out.
        let Some(entry) = entry else { return true };
        if !ev.ctx.hold_bytes(entry.bytes) {
            return false;
        }
        self.bytes = self.bytes.saturating_add(entry.bytes);
        self.sheets.push(entry);
        true
    }
}

