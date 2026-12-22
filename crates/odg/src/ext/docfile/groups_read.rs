    let mut repeated = false;
    for child in root.elements() {
        let csc = sc.enter(child);
        if !csc.is(child, "group") {
            continue;
        }
        r.saw_element();
        r.take_items(1 + child.attrs.len())?;
        let (page, name) = (child.attr("page").unwrap_or_default(), child.attr("name").unwrap_or_default());
        r.take_bytes(page.len().saturating_add(name.len()))?;
        let number = |attr: &str| child.attr(attr).and_then(diacraft_sheetxml::passthrough::canonical_u32).unwrap_or(1).max(1);
        // An entry with no `nth` is keyed by the name alone (the writer saw it unique); one with an `nth` that is no number is the first of its name, as it always was.
        let nth = child.attr("nth").map(|_| number("nth"));
        let (page_key, key) = ((page.to_owned(), number("page-nth")), (name.to_owned(), nth));
        let (cells, sections, gone) = delta_of(r, child, &csc)?;
        let markers = read_markers(r, root, child, &csc)?;
        let number_of = |attr: &str| child.attr(attr).and_then(diacraft_sheetxml::passthrough::canonical_u32);
        // The frame the entry keeps: both attributes, each four numbers; anything else keeps none, and the group is the box of its members.
        let frame = kept_frame_of(r, child);
        let entry = GroupEntry {
            id: number_of("id"),
            master: number_of("master"),
            master_shape: number_of("master-shape"),
            cells,
            sections,
            gone,
            item: None,
            entry: true,
            frame,
            markers,
        };
        match groups.pages.entry(page_key).or_default().entry(key) {
            std::collections::hash_map::Entry::Vacant(slot) => {
                slot.insert(entry);
            }
            std::collections::hash_map::Entry::Occupied(_) => repeated = true,
        }
    }
    if repeated {
        r.warn_once("diacraft_group_repeated", || "DiaCraft's document file holds two entries for one group: the first is read".to_owned());
    }
    // The items of the groups: the VSDX data of a group, found by the same key as its entry; an item for a key with no entry makes an entry that holds nothing else.
    for child in root.elements() {
        let csc = sc.enter(child);
            continue;
        }
        r.saw_element();
        r.take_items(1 + child.attrs.len())?;
        let (page, name) = (child.attr("page").unwrap_or_default(), child.attr("name").unwrap_or_default());
        r.take_bytes(page.len().saturating_add(name.len()))?;
        let number = |attr: &str| child.attr(attr).and_then(diacraft_sheetxml::passthrough::canonical_u32).unwrap_or(1).max(1);
        let nth = child.attr("nth").map(|_| number("nth"));
        let (page_key, key) = ((page.to_owned(), number("page-nth")), (name.to_owned(), nth));
        let entry = groups.pages.entry(page_key).or_default().entry(key).or_insert_with(|| GroupEntry {
            id: None,
            master: None,
            master_shape: None,
            cells: diacraft_doc::Cells::new(),
            sections: Vec::new(),
            gone: Vec::new(),
            item: None,
            entry: false,
            frame: None,
            sides: None,
            markers: Vec::new(),
        });
        if entry.item.is_none() {
            entry.item = Some(item);
        } else {
            r.report.carry.left_out = r.report.carry.left_out.saturating_add(1);
            r.warn_once("diacraft_item_ambiguous", || "DiaCraft's document file has two items for one group: the first is read".to_owned());
        }
    }
