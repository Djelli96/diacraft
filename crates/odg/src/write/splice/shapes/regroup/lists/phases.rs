        let file: Vec<u32> = self.file_kids.get(list as usize).cloned().unwrap_or_default();
        self.ed.work.charge_steps(file.len().saturating_add(items.len()))?;
        let fixed: Vec<u32> = self.children.get(list as usize).cloned().unwrap_or_default();
        let place: HashMap<u32, usize> = file.iter().enumerate().map(|(i, o)| (*o, i)).collect();
        let own: Vec<(u32, usize)> = items
            .iter()
            .filter_map(|item| match item {
                Item::File(ord) => place.get(ord).map(|p| (*ord, *p)),
                Item::New(_) => None,
            })
            .collect();
        let positions: Vec<usize> = own.iter().map(|(_, p)| *p).collect();
        let run: HashSet<usize> = longest_run(&positions).into_iter().collect();
        let empty = group.is_some_and(|g| g.close_start == g.end);
        let face_first = list != 0 && self.faces.contains(&list.saturating_add(1)) && fixed.first().copied() == Some(list.saturating_add(1));
        let start = match group {
            None => file.first().map(|o| element(scan, *o).map(|s| s.lead)).transpose()?.unwrap_or_else(|| scan.first_place.unwrap_or(scan.open.1)),
            Some(g) if empty => g.open.1.saturating_sub(2),
            Some(g) if face_first => element(scan, list + 1).map(|s| s.end).unwrap_or(g.close_start),
            Some(g) => file.first().map(|o| element(scan, *o).map(|s| s.lead)).transpose()?.unwrap_or(g.close_start),
        };
        let first_stayer = items.iter().find_map(|item| match item {
            Item::File(ord) if stay.contains(ord) => Some(*ord),
            _ => None,
        });
        let before_first = match first_stayer {
            Some(ord) => element(scan, ord)?.lead,
            None => start,
        };
        let mut puts: Vec<Put> = Vec::new();
        if empty && !items.is_empty() {
            let g = group.ok_or(WriteError::Mismatch("a page has no group to open"))?;
            self.ed.splicer.insert(g.open.1.saturating_sub(2), ">".to_owned());
        }
            let at = if empty { start } else { file.first().map(|o| element(scan, *o).map(|s| s.lead)).transpose()?.unwrap_or(start) };
            self.add_face(list, edit, at, &mut puts)?;
        }
        self.ed.work.charge_steps(kept_here.len())?;
        let mut before_shape: HashMap<u32, Vec<u32>> = HashMap::new();
        for &(before, kept) in kept_here {
            if let Some(ord) = before {
                before_shape.entry(ord).or_default().push(kept);
            }
        }
        let mut anchor: Option<usize> = None;
        for item in items {
            if let Item::File(ord) = item
                && stay.contains(ord)
            {
                anchor = Some(element(scan, *ord)?.end);
                continue;
            }
            let at = anchor.unwrap_or(before_first);
            // The kept elements that go in front of this shape go where it does, before it.
            if let Item::File(ord) = item {
                for &kept in before_shape.get(ord).map_or(&[][..], Vec::as_slice) {
        for &(before, kept) in kept_here.iter().filter(|(b, _)| b.is_none_or(|o| stay.contains(&o))) {
            let at = match before {
                Some(o) => element(scan, o)?.lead,
                None => anchor.unwrap_or(before_first),
            };
        let mut order: Vec<(usize, u8, usize, u32)> = Vec::new();
        order.try_reserve_exact(fixed.len() + stay.len() + puts.len()).map_err(|_| starved(puts.len()))?;
        for ord in fixed.iter().copied().chain(stay.iter().copied()) {
            order.push((element(scan, ord)?.lead, 1, 0, ord));
        }
        order.extend(puts.iter().map(|p| (p.at, 0, p.seq, p.item)));
        order.sort_unstable();
        if let Some(slot) = self.children.get_mut(list as usize) {
            *slot = order.into_iter().map(|(_, _, _, ord)| ord).collect();
        }
        Ok(())
    let top = tree.items(ListAt::Page).unwrap_or_default();
    ed.work.charge_steps(top.len())?;
    let mut place_of: HashMap<usize, i64> = HashMap::new();
    for (i, item) in top.iter().enumerate() {
        if let (Item::New(k), true) = (item, z) {
            place_of.insert(*k, i64::try_from(i).unwrap_or(i64::MAX));
        }
    }
    let homes = tree.homes();
    for (i, shape) in scan.shapes.iter().enumerate() {
        let ord = u32::try_from(i + 1).unwrap_or(u32::MAX);
        if gone.get(i + 1).copied().unwrap_or(false) || homes.contains_key(&ord) {
            continue;
        }
        if let Some(list) = children.get_mut(shape.parent as usize) {
            list.try_reserve(1).map_err(|_| starved(scan.shapes.len()))?;
            list.push(ord);
        }
    }
    let mut file_kids: Vec<Vec<u32>> = filled(scan.shapes.len() + 1, Vec::new())?;
    for (i, shape) in scan.shapes.iter().enumerate() {
        if let Some(list) = file_kids.get_mut(shape.parent as usize) {
            list.try_reserve(1).map_err(|_| starved(scan.shapes.len()))?;
            list.push(u32::try_from(i + 1).unwrap_or(u32::MAX));
        }
    }
