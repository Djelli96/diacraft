
use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;

    let walk = walk_members(doc, page, true)?;
    let doomed: Vec<u32> = if delete_shapes_too {
        walk.listed
            .iter()
            .filter(|(_, _, list)| {
                let mut any = false;
                for ix in list {
                    if gone.contains(ix) {
                        any = true;
                    } else if known.contains(ix) {
                        return false;
                    }
                }
                any
            })
            .map(|(_, id, _)| *id)
            .collect()
    } else {
        Vec::new()
    };
        Ok(_) => None,
        Err(below) => ix.checked_sub(u32::try_from(below).unwrap_or(u32::MAX)),
    }
    let page_part = page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?;
    let sheet = Arc::make_mut(&mut page_part.sheet);
    let section = sheet.section_mut(&key())?;
    section.retain_rows(|row| row.ix.is_none_or(|ix| !gone.contains(&ix)));
    for row in section.rows.iter_mut() {
        if let Some(ix) = row.ix
            && let Some(moved) = renumber(ix)
            && moved != ix
        {
            Arc::make_mut(row).ix = Some(moved);
        }
    }
        let next: BTreeSet<u32> = list.iter().filter_map(|ix| renumber(*ix)).collect();
        if next.iter().copied().eq(list.iter().copied()) {
            continue;
        }
        writes.push((
            SheetRef::Shape(ShapeRef { owner: Owner::Page(page), path: path.clone() }),
            CellAddr::direct("LayerMember"),
            CellEdit::Value(Value::from_text(&member_text(&next))),
        ));
    }
    let lists_written = writes.len();
    write_cells(doc, writes)?;
