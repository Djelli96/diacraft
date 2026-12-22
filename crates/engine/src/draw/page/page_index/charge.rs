}

impl Charge {
    /// Update the retained allocation prices after insertion and return the amount to publish.
        self.entries = self.entries.saturating_sub(old).saturating_add(new);
        // The table rounds up to a power of two buckets. Allow a control byte per bucket, alignment and a trailing control group.
        let buckets = capacity.checked_next_power_of_two().unwrap_or(usize::MAX);
        let table = law_bytes(buckets.saturating_mul(size_of::<(usize, Entry)>() + 1).saturating_add(32));
        self.table = self.table.max(table as u64);
        self.entries.saturating_add(self.table)
    }
}

