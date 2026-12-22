    let removed = taken.is_some();
    if !draws && !waits && !removed {
        Some(theme) if theme != 0 && draws => {
            let theirs = through.as_ref().map(|(_, links)| *links);
            [0, 1, 2].map(|f| decide(family(own, f), theirs.map(|links| family(links, f)), theme))
        }
        _ => [Follow::Nothing; 3],
    };
    let (stands, theirs) = match through {
        Some((at, links)) => (Some(at), links),
        None => (None, Links::default()),
    };
    let mut edit = ShapeEdit { path: path.to_vec(), families, stands, theirs, ..ShapeEdit::default() };
            continue;
        }
        let Some(cell) = shape.sheet.cell(name) else { continue };
        let Some(now) = cell.value.as_ref().and_then(whole) else { continue };
        // A number of its own: not the page's (65534), not a custom scheme (65535), not a formula's, and not what the page selects already.
        if now == 65_534 || now == 65_535 || cell.formula != FormulaSlot::Absent {
            continue;
        }
            // A custom set's number says that the cell's formula names a master: a shape that is to take it follows the page.
            let number = if (i == 1 && number == CUSTOM_SCHEME) || (waits && number != 0) { FOLLOW_PAGE } else { number };
            if now != number {
                edit.selectors.push((i, number));
            }
        }
    }
    let mut kept_by_theme_lock = false;
    if !taken.is_empty() || !edit.selectors.is_empty() {
        // Locks are looked up only for a shape that has a number of its own to change: most have none.
        if removed {
            // Any of the theme locks keeps the shape as Remove Theme left it.
            kept_by_theme_lock = LOCKS.iter().flat_map(|locks| locks.iter()).any(|lock| locked(resolver, worked, &at, lock));
            edit.takes = if kept_by_theme_lock { &[] } else { taken };
        } else {
            let asked = edit.selectors.len();
            edit.selectors.retain(|(i, _)| LOCKS.get(*i).is_none_or(|locks| !locks.iter().any(|lock| locked(resolver, worked, &at, lock))));
            kept_by_theme_lock = edit.selectors.len() < asked;
        }
    }
        && draws
        && edit.stands.is_some()
        && edit.selectors.iter().any(|(i, _)| SELECTORS.get(*i) == Some(&COLOUR_SCHEME))
        && shape.sheet.cell(COLOUR_SCHEME).and_then(|c| c.value.as_ref()).and_then(whole) == Some(0)
    {
    let writes = !edit.takes.is_empty() || edit.families.iter().any(|f| *f != Follow::Nothing) || !edit.selectors.is_empty();
    if writes || kept_by_theme_lock {
        // A shape on a locked layer is not written into: passed over, and counted. Its list is read only when it has something to change or a theme
        // lock kept its numbers. **The master's shape it reads a family through is held as it is**: linked, it would change the look of the shape the theme passes over.
                return Err(Problem::failed(format!("a theme is applied to at most {MAX_THEMED_SHAPES} shapes of a page at a time")));
            }
