}

impl Entry {
    /// The facts allocation and the chunk header the weak pointer can keep alive after the shapes go. Each has two reference counts.
    /// A nonempty master list has its own allocation. The entry itself is in the hash table.
        const COUNTS: usize = 2 * size_of::<usize>();
        const FIXED: usize = law_bytes(COUNTS + size_of::<Facts>()) + law_bytes(COUNTS + size_of::<Vec<Arc<Shape>>>());
        let masters = &*self.facts.masters;
        let extra = if masters.is_empty() { 0 } else { law_bytes(std::mem::size_of_val(masters)) };
        let names = &*self.facts.names;
        let marks = if names.is_empty() { 0 } else { law_bytes(std::mem::size_of_val(names)) };
        let inner = &*self.facts.inner;
        let held = if inner.is_empty() { 0 } else { law_bytes(std::mem::size_of_val(inner)) };
        (FIXED as u64).saturating_add(extra as u64).saturating_add(marks as u64).saturating_add(held as u64)
    }

    /// Pruning releases the allocations behind a dead entry and retains the table itself.
        let alive = self.chunk.strong_count() > 0;
        if !alive && let Some(charge) = charge {
            charge.entries = charge.entries.saturating_sub(self.allocation_bytes());
        }
        alive
    }

    /// Whether the figures are what a walk of the chunk finds where it stands `depth` deep.
        self.depth == depth || (!self.facts.cut && depth.saturating_add(self.facts.levels) <= MAX_SHAPE_DEPTH.saturating_add(1))
    }
}

