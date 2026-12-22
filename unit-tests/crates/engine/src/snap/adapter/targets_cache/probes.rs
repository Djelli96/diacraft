
impl TargetsCache {
    /// What the last target set built, for the measurements of `equal.rs`.
        self.held.lock().ok().and_then(|held| held.as_ref().map(|c| *c.built.targets.report()))
    }
