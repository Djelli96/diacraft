/// the entry of the shape, when one is asked for.
#[derive(Default)]
}

impl ShapePaths {
    /// The path to the first shape with `id`: the place of each shape from the top level down.
        let mut entry = *self.by_id.get(&id)?;
        let mut path = Vec::new();
        loop {
            let found = self.entries.get(usize::try_from(entry).ok()?)?;
            path.push(found.at);
            if found.parent == NO_PARENT {
                break;
            }
            // Parents are always earlier entries, so a walk up ends; the depth bound is for a map the model did not build.
            if path.len() > MAX_SHAPE_DEPTH {
                return None;
            }
            entry = found.parent;
        }
        path.reverse();
        Some(path)
    }

        (self.entries.len() as u64).saturating_mul(2).saturating_add(self.by_id.len() as u64)
    }
