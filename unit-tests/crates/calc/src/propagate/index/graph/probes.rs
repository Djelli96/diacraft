    pub(crate) fn targets_agree(&self) -> bool {
        let noted: usize = self.targets.values().map(HashSet::len).sum();
        noted == self.cross.len() && self.cross.keys().all(|(sheet, place)| self.targets.get(sheet).is_some_and(|places| places.contains(place)))
    }
