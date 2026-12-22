}

impl Frame {
    /// The ancestor of this frame at `depth` (itself when `depth` is its own), found by jumps of a power of two; `steps` counts the jumps.
        let mut at = self;
        let mut distance = self.depth.checked_sub(depth)?;
        while distance > 0 {
            let jump = usize::try_from(distance.ilog2()).ok()?;
            at = at.up.get(jump)?;
            steps.set(steps.get().saturating_add(1));
            distance -= 1usize << jump;
        }
        Some(at)
    }
}

    fn drop(&mut self) {
        if self.own.is_empty() {
            return;
        }
        let mut declared = self.shared.declared.borrow_mut();
        for prefix in self.own.keys() {
            if let Some(list) = declared.get_mut(prefix)
