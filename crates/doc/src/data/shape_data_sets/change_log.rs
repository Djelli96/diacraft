#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChangeLog {
    pub lists: Vec<LogList>,
    pub kept: Kept,
}

        let mut lists: Vec<LogList> = Vec::new();
        let mut items = 0usize;
        let kept = read_children(el, |list| {
            if lists.len() >= MAX_LOG_ITEMS {
                return Err(ShapeDataSetsError::TooManyLogItems);
            }
            let mut read = Vec::new();
            let kept = read_children(list, |item| {
                if local(&item.name) != ITEM {
                    return Ok(false);
                }
                items = items.saturating_add(1);
                if items > MAX_LOG_ITEMS {
                    return Err(ShapeDataSetsError::TooManyLogItems);
                }
                read.push(LogItem {
                    name: Arc::from(item.attrs.get(NAME).unwrap_or_default()),
                    kept: Kept { raw: other_attrs(item, &[NAME]), kept: read_children(item, |_| Ok(false))? },
                });
                Ok(true)
            })?;
            lists.push(LogList { name: Arc::clone(&list.name), items: read, kept: Kept { raw: list.attrs.clone(), kept } });
            Ok(true)
        })?;
        Ok(ChangeLog { lists, kept: Kept { raw: el.attrs.clone(), kept } })
    }

        let lists = self
            .lists
            .iter()
            .map(|list| {
                let items = list
                    .items
                    .iter()
                    .map(|item| element(ITEM, attrs_with(&[(NAME, &item.name)], &item.kept.raw), Vec::new(), &item.kept.kept))
                    .collect();
                element(&list.name, list.kept.raw.clone(), items, &list.kept.kept)
            })
            .collect();
        element(CHANGE_LOG, self.kept.raw.clone(), lists, &self.kept.kept)
    }
}

