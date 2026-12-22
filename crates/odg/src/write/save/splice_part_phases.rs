    let bytes: &[u8] = &part;
    if diacraft_container::xml_scan::is_utf16(bytes) {
        return Err(WriteError::Unsupported("a change to a part written in UTF-16"));
    }
    let mut editor = Editor {
        bytes,
        splicer: Splicer::new(bytes),
        kid_edits: Vec::new(),
        inserted: Vec::new(),
        zero: Vec::new(),
        tier2_edited: Vec::new(),
        pictures,
        style_names: &part_ctx.styles.names,
        common_text: String::new(),
        kept: shapes::KeptMarkup::default(),
        doc: part_ctx.doc,
        resolver: diacraft_doc::Resolver::new(part_ctx.doc),
    let content = kind == PartKind::Content;
    let structural = content && part_ctx.structure.any();
    let backing = &part_ctx.plans.back;
    let restyled = pages.iter().any(|p| {
        p.shapes.iter().any(|s| s.style.is_some() || s.text.is_some() || s.tier2.is_some() || mirrored(s)) || !p.new.is_empty() || !p.faces.is_empty()
    }) || (content && part_ctx.added.iter().any(|p| !p.new.is_empty()))
        || (!content && backing.masters.iter().any(|m| m.contents.as_ref().is_some_and(|d| !d.new.is_empty())));
    let puts_styles = restyled
        || pages.iter().any(|p| !p.deleted.is_empty())
        || (content && !part_ctx.structure.deleted.is_empty())
        || (!content && !backing.removed.is_empty());
    let wants_book = puts_styles || pages.iter().any(|p| p.glue.iter().any(|g| g.to.is_some()));
    let mut others: Vec<(Fam, String)> = part_ctx.taken.to_vec();
    if work.model_path && content {
        others.extend(shapes::held_graphic_names(part_ctx.doc, work)?);
    let mut common_names: Vec<String> = Vec::new();
    if restyled {
        let (autos, commons) = other_names(source, kind, limits, work)?;
        others.extend(autos);
        common_names = commons;
    }
    let inside: HashSet<(usize, u32)> = pages
        .iter()
        .flat_map(|p| {
            let (PageSource::Page(at) | PageSource::MasterPage(at)) = p.source;
            p.shapes
                .iter()
                .filter(|s| {
                    s.text.is_some() || s.geo.is_some() || s.alt.is_some() || s.glue_rows.is_some() || s.flip.is_some() || s.extrusion.is_some()
                })
                .map(move |s| (at, s.ord))
                .chain(p.survivors.iter().filter(|(id, _)| p.target_flips.contains_key(id)).map(move |(_, ord)| (at, *ord)))
        })
        .collect();
    let page_layers: HashSet<usize> = pages
        .iter()
        .filter(|p| !p.layer_flags.is_empty())
        .map(|p| {
            let (PageSource::Page(at) | PageSource::MasterPage(at)) = p.source;
            at
        })
        .collect();
    let annotation_pages: HashSet<usize> = if content {
        pages
            .iter()
            .filter(|p| p.held_at.is_some() && p.comments.as_ref().is_some_and(|c| !c.remove.is_empty()))
            .map(|p| {
                let (PageSource::Page(at) | PageSource::MasterPage(at)) = p.source;
                at
            })
            .collect()
    } else {
        HashSet::new()
    };
    let writes_comments = |p: &&PageDiff| p.comments.as_ref().is_some_and(|c| !c.list.is_empty());
    let holder_names = content && (pages.iter().any(writes_comments) || part_ctx.added.iter().any(writes_comments));
    let writes_objects = |p: &&PageDiff| p.new.iter().any(|n| shapes::writes_kept_markup(&n.shape));
    let holder = content && (pages.iter().any(writes_objects) || part_ctx.added.iter().any(writes_objects));
    let ask = Ask {
        styles: wants_book || !part_ctx.plans.plans.is_empty() || part_ctx.plans.back.any() || looks_for_orphans || structural,
        inside,
        page_layers,
        annotation_pages,
        holder_names,
        holder,
    };
    let scan::Scan {
        pages: scan_pages,
        scopes,
        hrefs,
        defs,
        auto,
        layouts,
        kids,
        max_id,
        body,
        drawing_scope,
        version,
        common,
        markers: held_markers,
        common_styles,
        marker_refs,
        faces,
        fonts,
        children,
        master_styles,
        layer_set,
        doc_layers,
        ..
    } = scan;
        masters_inserted: Vec::new(),
        masters_removed: Vec::new(),
    // A `content.xml` with no `office:automatic-styles` gets the element, before `office:body` where the schema puts it, when a style is put in it (the scan finds
    // `office:body` in `content.xml` only).
    // A flat drawing puts it at its place in the order: before the first of `office:master-styles` and `office:body`.
    } else {
        None
    };
    // Where `office:font-face-decls` is made when the document has none (it is asked for then and no other time): a flat drawing's is before the first of its styles
    // children, which R30 puts after it.
    let fonts_at = if flat {
        // The new flags of the layers of the page's own layer set, written on its `draw:layer` elements as the document's set has them.
        editor.reflag_layers(&page.layers, &diff.layer_flags)?;
    }
        for (page_at, done) in wrote.pages {
            for (ordinal, carried) in done.new_tier2 {
            let mut all = Vec::new();
            all.try_reserve_exact(page.shapes.len().saturating_add(1))
                .map_err(|_| WriteError::Limit { what: "memory for the pages taken away", max: page.shapes.len() as u64 })?;
            all.resize(page.shapes.len().saturating_add(1), true);
        // The pages of `content.xml` that were resized name their master page.
        PartKind::Content => {
    // The markers the line ends of this save name go into `office:styles` of `styles.xml`: those the styles of `content.xml` name, and those a master page's
    // shape does.
        wanted.extend(editor.markers.iter().copied());
        // A marker the save took out of the styles of `content.xml` goes when no style of this part names it either, as it stood (the master pages' shapes edited
        // by this save are not looked into: one of them that stopped naming a marker leaves it for a later save).
        editor.put_held_paragraphs()?;
    }
    editor.finish_styles();
    editor.count_index_walks();
    editor.finish_faces();
    if editor.texts.style_attributes_left > 0 {
        editor.notes.push(SaveNote::StyleAttributesNotWritten { attributes: std::mem::take(&mut editor.texts.style_attributes_left) });
    }
    let (faces_added, restructured) = (text_styles.faces_added, text_styles.restructured);
    let styles = book.map(|b| b.written).unwrap_or_default();
    let written = std::mem::take(&mut splicer.written);
        }
    }
    edited.extend(new_tags);
    drop(written);
    let part = splicer.apply(work, limits)?;
            faces: faces_added,
            restructured,
            tier2,
            read_back,
            glued,
        },
    ))
