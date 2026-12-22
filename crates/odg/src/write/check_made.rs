    outs: &[(PartKind, PartOut)],
    limits: &Limits,
    work: &mut WriteWork,
    if outs.iter().all(|(_, out)| out.kid_edits.is_empty()) {
        return Ok(());
    }
    let failed = |words: &str| WriteError::SelfCheck(words.to_owned());
    let mut made = Made::open(bytes, flat, limits, work)?;
    for (kind, out) in outs {
        if out.kid_edits.is_empty() {
            continue;
        }
        let name = if *kind == PartKind::Content { "content.xml" } else { "styles.xml" };
        let part = made.part(name, work)?.ok_or_else(|| failed("an outline was written in a part the package does not hold"))?;
        let ask = Ask { styles: false, inside: out.kid_edits.iter().map(|(page, ord, _)| (*page, *ord)).collect(), ..Ask::default() };
        let mut scan =
            scan_part_asking(&part, *kind, &ask, limits, work).map_err(|e| WriteError::SelfCheck(format!("the part made does not scan: {e}")))?;
        let mut own = WriteWork { step_cap: work.step_cap, byte_cap: work.byte_cap, ..WriteWork::default() };
        for (page, ord, attrs) in &out.kid_edits {
            let shape = scan
                .pages
                .get(*page)
                .and_then(|p| p.shape(*ord))
                .copied()
                .ok_or_else(|| failed("a shape whose outline was written is not in the part"))?;
            let geometry = scan
                .kids
                .get(shape.kids.0 as usize..shape.kids.1 as usize)
                .unwrap_or_default()
                .iter()
            let (open, scope) = geometry.ok_or_else(|| failed("a shape whose outline was written has no geometry element"))?;
            check_tag(&part, &mut scan.scopes, open, scope, attrs, limits, &mut own)?;
            work.checked_outlines = work.checked_outlines.saturating_add(1);
        }
        work.checked_tag_bytes = work.checked_tag_bytes.saturating_add(own.attribute_bytes);
        work.checked_attributes = work.checked_attributes.saturating_add(own.checked_attributes);
    }
    Ok(())
}

/// Reads back the markers the splice of `styles.xml` wrote: each is in `office:styles` once, and draws the form this save wrote.
    let Some((_, out)) = outs.iter().find(|(kind, out)| *kind == PartKind::Styles && !(out.markers.is_empty() && out.markers_removed.is_empty()))
    else {
        return Ok(());
    };
    let mut made = Made::open(bytes, flat, limits, work)?;
    let part =
        made.part("styles.xml", work)?.ok_or_else(|| WriteError::SelfCheck("a marker was written in a part the package does not hold".to_owned()))?;
}

/// Reads back the paragraphs each part's splice rewrote, in the part as the package now holds it.
    if outs.iter().all(|(_, out)| out.texts.is_empty()) {
        return Ok(());
    }
    let mut made = Made::open(bytes, flat, limits, work)?;
    for (kind, out) in outs {
        if out.texts.is_empty() {
            continue;
        }
        let name = if *kind == PartKind::Content { "content.xml" } else { "styles.xml" };
        let part =
            made.part(name, work)?.ok_or_else(|| WriteError::SelfCheck("a text was written in a part the package does not hold".to_owned()))?;
    }
    Ok(())
}

/// Reads back the styles each part's splice made, in the part as the package now holds it.
    if outs.iter().all(|(_, out)| out.styles.is_empty() && out.faces.is_empty()) {
        return Ok(());
    }
    let mut made = Made::open(bytes, flat, limits, work)?;
    for (kind, out) in outs {
        if out.styles.is_empty() && out.faces.is_empty() {
            continue;
        }
        let name = if *kind == PartKind::Content { "content.xml" } else { "styles.xml" };
        let part = made.part(name, work)?.ok_or_else(|| WriteError::SelfCheck("a style was made in a part the package does not hold".to_owned()))?;
        check_styles(&part, &out.styles, &out.faces, *kind, limits, work)?;
    }
    Ok(())
}

