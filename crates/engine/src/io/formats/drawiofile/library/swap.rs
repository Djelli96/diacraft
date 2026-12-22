
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

    let mut uses = vec![BTreeMap::new(); marks.targets.len()];
    for mark in &marks.list {
        if let Some(on) = uses.get_mut(mark.target) {
            let count: &mut u64 = on.entry(mark.page).or_default();
            *count = count.saturating_add(1);
        }
    }
        if let Some(part) = doc.pages.get(page) {
            for (id, rows) in glued_rows(part, &ids) {
                glued.insert((page, id), rows);
            }
        }
    }
    for (at, mark) in marks.list.iter().enumerate() {
        let Some(part) = page_mut(doc, mark.page) else { continue };
        let Some(slot) = navigate(&mut part.shapes, &mark.path) else { continue };
        let stand_in: &Shape = slot;
        let made = masters.get(mark.target).and_then(Option::as_ref).and_then(|master| Some((master, instance(stand_in, mark, master)?)));
        let Some((master, (mut shape, own))) = made else {
            // The shape stays the stand-in it was.
            let mut shape = (**slot).clone();
            strip_marks(Arc::make_mut(&mut shape.sheet));
            *slot = Arc::new(shape);
            *failed.entry(mark.key).or_default() += 1;
            continue;
        };
        let rows = glued.get(&(mark.page, mark.id)).unwrap_or(&none);
        let waits = connection(Arc::make_mut(&mut shape.sheet), mark, master, rows);
        *slot = Arc::new(shape);
        if waits {
            pending.push(Pending { mark: at, own });
        }
    }
    let decided: Vec<Settled> = {
        let reader = Reader::new(doc);
        pending
            .iter()
            .filter_map(|p| {
                let mark = marks.list.get(p.mark)?;
                let master = masters.get(mark.target).and_then(Option::as_ref)?;
                let part = doc.pages.get(mark.page)?;
                let at = ShapeRef { owner: Owner::Page(part.id), path: mark.path.clone() };
                let theirs: Vec<(u32, (f64, f64))> = reader.connection_points(&at).into_iter().map(|c| (c.index, (c.x, c.y))).collect();
                let places: Vec<(f64, f64)> = p.own.iter().map(|o| reader.to_page(&at, o.at)).collect();
                let used = glued.get(&(mark.page, mark.id)).unwrap_or(&none);
                let free = master.rows.iter().copied().max().map_or(0, |highest| highest.saturating_add(1));
                let (rows, shifts) = settle(&p.own, used, &theirs, &places, free);
                Some((p.mark, rows, shifts))
            })
            .collect()
    };
    for (at, rows, shifts) in decided {
        let Some(mark) = marks.list.get(at) else { continue };
        put_rows(doc, mark.page, &mark.path, rows);
        moves.entry(mark.page).or_default().insert(mark.id, shifts);
    }
}
    for (page, shifts) in moves {
        let shifts: HashMap<u32, HashMap<u32, u32>> = shifts.into_iter().filter(|(_, m)| m.iter().any(|(old, new)| old != new)).collect();
        if shifts.is_empty() {
            continue;
        }
        if let Some(part) = page_mut(doc, page) {
            reglue(part, &shifts);
        }
    }
    let mut again: Vec<(usize, u64)> = failed.into_iter().collect();
    again.sort_unstable();
    for (key, n) in again {
        if let Some((key, name)) = marks.keys.get(key) {
            back_to_stand_ins(report, key, name, n);
        }
    }
    let kept = KeptPageIndex::default();
    let _pages_in_use = InUse::enter(&kept);
    let mut alike = Alike::default();
    for (mark, master) in marks.list.iter().filter_map(|m| masters.get(m.target).and_then(Option::as_ref).map(|p| (m, p))).filter(|(_, p)| p.grouped)
    {
        let Some(page) = doc.pages.get(mark.page).map(|p| p.id) else { continue };
        // A refusal leaves the instance without its members listed, which the resolver and the renderer take from the master.
        crate::stencil::attach_members(doc, page, mark.id, master.id, 0).ok();
        paint_parts(doc, mark, master);
        share_alike(doc, mark, master.id, &mut alike);
    }
