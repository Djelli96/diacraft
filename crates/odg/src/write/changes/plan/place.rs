    for (k, n) in diff.new.iter().enumerate() {
        if let Some(group) = n.parent {
            let place = u32::try_from(pseudo + k).unwrap_or(u32::MAX);
            children.get_mut(pseudo + group).ok_or(WriteError::Mismatch("a new shape is a member of a group that is not made"))?.push(place);
        }
    }
    let faces: Vec<(usize, bool)> = wrote.iter().enumerate().filter_map(|(k, w)| w.face.map(|behind| (k, behind))).collect();
    let extra = children.len();
    children.try_reserve(faces.len()).map_err(|_| WriteError::Limit { what: "memory for the plan of a page", max: faces.len() as u64 })?;
    children.resize_with(extra + faces.len(), Vec::new);
    for (f, (k, behind)) in faces.iter().enumerate() {
        let place = u32::try_from(extra + f).unwrap_or(u32::MAX);
        let list = children.get_mut(pseudo + k).ok_or(WriteError::Mismatch("a new group's own figure is not in a group that is made"))?;
        if *behind {
            list.insert(0, place);
        } else {
            list.push(place);
        }
    }
    let mut after_ord: HashMap<u32, Vec<usize>> = HashMap::new();
    let mut after_new: HashMap<usize, Vec<usize>> = HashMap::new();
    let mut first: Vec<usize> = Vec::new();
    for (k, n) in diff.new.iter().enumerate().filter(|(_, n)| n.parent.is_none()) {
        match n.after {
        }
    }
    let mut out: Vec<u32> = Vec::with_capacity(top.len() + diff.new.len());
    let emit = |starts: &[usize], out: &mut Vec<u32>| {
        // Depth first, a stack of the new shapes still to be put: those after one shape come before those after the next.
        let mut stack: Vec<usize> = starts.iter().rev().copied().collect();
        while let Some(k) = stack.pop() {
            out.push(u32::try_from(pseudo + k).unwrap_or(u32::MAX));
            if let Some(next) = after_new.get(&k) {
                stack.extend(next.iter().rev().copied());
            }
        }
    };
    emit(&first, &mut out);
        out.push(ord);
        if let Some(list) = after_ord.get(&ord) {
            emit(list, &mut out);
        }
    }
    let mut at: Vec<usize> = Vec::with_capacity(diff.new.len());
    for n in &diff.new {
        // A member of a new group is put inside the group's element: no place of its own (and no text of its own, below).
        if n.parent.is_some() {
            at.push(scan.open.1);
            continue;
        }
        at.push(match n.after {
            // First on the page, after the children the schema puts before the shapes.
    let tops = texts.into_iter().enumerate().filter(|(k, _)| diff.new.get(*k).is_some_and(|n| n.parent.is_none()));
    if scan.empty {
        // A page written as an empty element (`<draw:page .../>`) ends where its start tag does: its last two bytes, `/>`, are replaced by `>`, the new shapes in the order
        // they were made and the end tag, in one edit **inside** the element, so that it goes with the element when the page is put in another place (an edit at
        // the edge of a unit that moves stays where the unit was).
        let end = scan.open.1;
        let mut body = String::from(">");
        for (_, text) in tops {
            body.push_str(&text);
        }
        body.push_str(&format!("</{}>", scan.qname));
        ed.splicer.replace(end.saturating_sub(2), end, body);
    } else {
        for (k, text) in tops {
            ed.splicer.insert(*at.get(k).ok_or(WriteError::Mismatch("a new shape has no place"))?, text);
        }
    }
