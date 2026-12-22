use std::sync::Arc;

use diacraft_container::xml::{El, Node};
        sheet: Arc::clone(&doc.sheet),
        pages: doc.pages.iter().map(|p| NativePage { id: p.id, name_u: p.name_u.clone(), sheet: Arc::clone(&p.sheet) }).collect(),
        styles: doc.styles.iter().map(|s| NativeStyle { name_u: s.name_u.clone(), sheet: Arc::clone(&s.sheet) }).collect(),
        new_page_layers: None,
        masters: r.master_pages.iter().map(|(name, &at)| (at, (name.clone(), None))).collect(),
        copies: sorted_copies(&r.master_copies),
    for (place, node) in root.children.iter_mut().enumerate() {
        let Node::El(child) = node else { continue };
        let csc = sc.enter(child);
        // A blob was read, and charged, with the list of them.
        if csc.is(child, "blob") {
            continue;
        }
        r.saw_element();
        r.take_items(1 + child.attrs.len())?;
        if csc.is(child, "data") {
    if let Some(inner) = child.elements().next() {
        // The nodes of the subtree, and the bytes of the names, values and texts in it, before it is copied.
        r.take_items(diacraft_sheetxml::passthrough::element_cost(inner))?;
        r.take_bytes(diacraft_sheetxml::passthrough::element_bytes(inner))?;
        doc.diacraft = Some(Arc::new(diacraft_sheetxml::passthrough::raw_element(inner)));
    }
    if let Some(inner) = child.elements().next() {
        r.take_items(diacraft_sheetxml::passthrough::element_cost(inner))?;
        r.take_bytes(diacraft_sheetxml::passthrough::element_bytes(inner))?;
        let windows = Arc::new(diacraft_sheetxml::passthrough::raw_element(inner));
        Arc::make_mut(doc.vsdx.get_or_insert_with(Default::default)).windows = Some(windows);
    }
        if let Some(text) = child.attr(name) {
            r.take_bytes(text.len())?;
            *slot = Some(Arc::from(text));
        }
    }
    // The isometric angles: one attribute, the texts apart by blanks.
    if let Some(text) = child.attr("angles") {
        r.take_bytes(text.len())?;
        words.angles = text.split_whitespace().take(diacraft_doc::MAX_SNAP_ANGLES_READ).map(Arc::from).collect();
    }
    doc.set_snap_words(&words);
    let sheet = Arc::make_mut(&mut doc.sheet);
    charge_overlay(r, sheet, &sections, &gone)?;
            if let Some(name) = s.name_u.as_deref() {
                by_name.entry(name.to_owned()).or_insert(at);
            }
        }
            let sheet = Arc::make_mut(&mut style.sheet);
            charge_overlay(r, sheet, &sections, &gone)?;
        }
        None => r.warn("diacraft_style_unknown", || {
            "DiaCraft's document file holds data for a style sheet the drawing no longer has by that name".to_owned()
        }),
    }
        return Err(OdgError::TooComplex { what: "masters", max: diacraft_doc::MAX_MASTERS as u64 });
    }
    let mut colors: Vec<ColorEntry> = Vec::new();
    for c in child.elements() {
        if let (Some(ix), Some(rgb)) = (c.attr("ix").and_then(diacraft_sheetxml::passthrough::canonical_u32), c.attr("rgb")) {
            if colors.len() >= diacraft_doc::MAX_COLOR_ENTRIES {
                return Err(OdgError::TooComplex { what: "colours", max: diacraft_doc::MAX_COLOR_ENTRIES as u64 });
            }
            r.take_items(2)?;
            r.take_bytes(rgb.len())?;
            colors.push(ColorEntry { ix, rgb: Arc::from(rgb) });
        }
    }
    doc.colors = Arc::new(colors);
        let Some(id) = doc.pages.get(back).map(|p| p.id) else { continue };
        if let Some(page) = doc.pages.get_mut(at).filter(|p| p.back_page != Some(id)) {
            Arc::make_mut(page).back_page = Some(id);
        }
    }
