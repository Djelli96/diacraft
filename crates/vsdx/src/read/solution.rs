        let sc = Scope::empty().enter(root);
        let Some(row) = root.elements().find(|e| sc.enter(e).is(e, "Solution") && e.attr("Name") == Some("DiaCraft")) else {
        if bytes.len() as u64 > self.limits.max_solution_part_bytes {
            self.notes.warn("diacraft_not_kept", || {
                "the DiaCraft part of the file is larger than DiaCraft reads, so DiaCraft's own settings are not read and are left as they are"
                    .to_owned()
            });
        let version = data
            .attrs
            .iter()
            .find(|(k, _)| dsc.is_attr_in(k, "version", diacraft_doc::DIACRAFT_URN))
            .map(|(_, v)| v.chars().take(32).collect::<String>());
        let Some(version) = version else {
            self.notes.warn("diacraft_not_kept", || {
                "the DiaCraft data of the file states no version, so DiaCraft's own settings are not read and are left as they are".to_owned()
            });
            item_bytes = item_bytes.saturating_add(kept_bytes(item.wrapper));
            item_items = item_items.saturating_add(element_cost(item.wrapper));
        }
        let copy = kept_bytes(data).saturating_sub(item_bytes).saturating_add(price::SEEN_ENTRY_BYTES);
        let tree_held = self.take_exact(tree).is_ok();
        let copy_held = tree_held && self.take_bytes(copy).is_ok();
        if !(copy_held && self.take_items(element_cost(data).saturating_sub(item_items)).is_ok()) {
            if copy_held {
                self.give_bytes(price::with_margin(copy));
            }
            if tree_held {
                self.give_bytes(tree);
            }
            self.notes.warn("diacraft_not_kept", || {
                "the DiaCraft data of the file has more items than the document can keep, so DiaCraft's own settings are not read".to_owned()
            });
