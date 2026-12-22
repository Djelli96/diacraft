    /// The most a side's container may weigh ([`weight`]; [`MAX_NAMED_BYTES`]). What the map and the names hold is bounded by twice it for each side, since the weight is more than the
    /// signatures are, and is held to four times it besides, a bound that is never reached.
        Interner { map: HashMap::new(), seen: Vec::new(), names: HashMap::new(), held: 0, budget }
    }

    /// The class of `signature`, which `side` holds: its number if the map has it, else a new one; none when it would pass the budget.
        // What a different signature holds: its bytes and the place the map keeps it in.
        let cost = (signature.len() as u64).saturating_add(ENTRY_BYTES);
        let next = self.map.len();
        let class = match self.map.entry(signature) {
            Entry::Occupied(known) => *known.get(),
            Entry::Vacant(free) => {
                let held = self.held.saturating_add(cost);
                if held > self.budget.saturating_mul(4) {
                    return Err(Stop);
                }
                free.insert(next);
                self.seen.push([false; 2]);
                self.held = held;
                next
            }
        };
        if let Some(slot) = self.seen.get_mut(class).and_then(|seen| seen.get_mut(side)) {
            *slot = true;
        }
        Ok(class)
    }
}

