
/// A qualified name call whose sheet can be located without executing a formula.
        let Ok(Some(target)) = ev.qualified(&self.path, env) else { return false };
        let change = match &target.sheet {
            SheetRef::Style(id) if !self.master_name => names.renamed_styles.get(id).map(|c| c.part),
            SheetRef::Master(id) if !self.master_name => names.renamed_masters.get(id).map(|c| c.part),
            SheetRef::Shape(at) if self.master_name && ev.steps(at.path.len()) => {
                master_of(ev, &target.sheet).and_then(|id| names.renamed_masters.get(&id)).map(|c| c.part)
            }
            SheetRef::Shape(at) if !self.master_name => ev
                .res
                .shape(at)
                .filter(|s| s.name.is_none() && s.name_u.is_none())
                .and_then(|s| s.master)
                .and_then(|id| names.renamed_masters.get(&id))
                .map(|c| c.instance),
            _ => None,
        };
        change.is_some_and(|c| match self.universal {
            Some(true) => c.universal,
            Some(false) => c.local,
            None => c.local || c.universal,
        })
    }
}

