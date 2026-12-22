use crate::limits::Limits;
use crate::package::Opened;
    let limits = &options.limits;
    work.member_positions = false;
    work.member_group_edits.clear();
    work.moved_pages.clear();
    work.stamped_groups.clear();
    work.step_cap = limits.max_write_steps;
    work.byte_cap = limits.max_write_bytes;
    work.figures = Arc::clone(&options.group_figures);
    work.hidden_text = Arc::clone(&options.hidden_text);
    work.sides = crate::ext::docfile::keyed_sides(doc, &options.group_sides, work)?;
    work.shown = Arc::clone(&options.shown_effects);
    work.shown_before = Arc::clone(&options.shown_effects_before);
    // A save into a file whose macro project of the other format the caller chose to leave out leaves it out of DiaCraft's document file (the file a model save made with
    // `drop_macros`, saved into again, is as that save made it).
    work.drop_macros = options.drop_macros;
    work.outline_rectangles = 0;
    if let Some(thumbnail) = &options.thumbnail {
        meta::check_thumbnail(thumbnail, limits)?;
    }
    // A flat drawing has no package: its save is one document (`flat.rs`); so is the save of a package as a flat document.
    if Form::of(original.bytes) == Form::Flat || options.form == Some(Form::Flat) {
    // An index no read made, or one that is not the drawing's, is refused before a byte is read: the cost it carries is what the gate goes by.
    check_index(doc, original.index, limits)?;
    // An index a save made goes with the bytes that save made: the baseline it holds for the pages the save changed is the model as saved.
    if original.index.fingerprint().is_some_and(|f| *f != fingerprint_of(&opened)) {
        return Err(WriteError::Mismatch(
            "the index is the one a save made for other bytes than these: a save's index goes with the package that save gave",
        ));
    }
    let figures = crate::figures::of(doc);
    work.model_walk_steps = figures.steps;
    work.model_shapes = figures.shapes;
    let grown = growth(&figures, &original.index.read_cost().figures);
    work.grown_bytes = grown;
    // The caller's model is alive while the file is read again, so the read is charged against what the model holds: a
    // save whose estimate is past the memory it may hold is refused here, before the read, and the read itself is held to what is left.
    work.estimated_memory = beside.holds(original.index.read_cost());
    work.memory_cap = limits.max_write_memory;
    let baseline_limits = save_limits(limits, original.index.read_cost(), &beside)?;
    let (baseline, report) = read(original.bytes, &baseline_limits).map_err(|e| baseline_error(e, &baseline_limits, limits))?;
    // The markers the file's data gave the drawing read are taken out of it as they are of the model.
    let (baseline, base_markers) = match crate::delmarkers::take(&baseline) {
        Some((without, markers)) => (without, Arc::new(markers)),
        None => (baseline, Arc::default()),
    };
    work.base_del_markers = base_markers;
    let cost = report.work.cost();
    work.file_styles.clone_from(&report.native.styles);
    work.take_markup_layers(&report.native);
    // The index the caller passed may have said less than the file costs: what the read cost is checked again, now that it is known.
    work.estimated_memory = work.estimated_memory.max(beside.holds(&cost));
    check_memory(&cost, &beside, limits)?;
    work.memory_room = limits.max_write_memory.saturating_sub(work.estimated_memory);
    work.set_tree_room(&cost, limits);
    work.baseline_read = report.work;
    // DiaCraft's document file: what the model holds of the document that the file lacks, or lacks now.
    let old_file = match opened.archive.position(crate::ext::docfile::PATH) {
        Some(at) => Some(opened.archive.inflate(at, &mut work.package).map_err(WriteError::Package)?),
        None => None,
    };
    // A layer the save declares in the document's layer set is read on every page that reads that set: the document file is planned against the markup as it will be.
    // A page with a layer set of its own reads that set with the flags the save writes in it.
        diff.pages.iter().filter(|p| !p.layer_flags.is_empty()).filter_map(|p| Some((p.held_at?, p.layer_flags.as_slice()))).collect();
    let declared;
    let native = if diff.new_layers.is_empty() && diff.layer_flags.is_empty() && own_flags.is_empty() {
        &report.native
    } else {
        let own = |h| report.index.page(h).is_some_and(|p| p.own_layers());
        &declared
    };
    let elements = crate::ext::docfile::Elements { st: &diff.structure, held: original.index, fresh: &report.index };
    // The names a shape's parent is written with: for a shape of the file whose links changed, and for a new shape whose links name a style sheet.
    let named = |sheet: &diacraft_doc::Sheet| [sheet.links.line, sheet.links.fill, sheet.links.text].iter().any(|l| l.is_some_and(|id| id != 0));
    if diff
        .pages
        .iter()
        .any(|p| p.shapes.iter().any(|s| s.style.as_ref().is_some_and(|e| e.parent.is_some())) || p.new.iter().any(|n| named(&n.shape.sheet)))
    {
        work.cells_compared = work.cells_compared.saturating_add(doc.styles.len() as u64);
    // The file copied, and the two statements of the media type changed when the other kind was asked for: the model is not edited either way. The first
    // save of a new drawing also gives a package that has none the thumbnail it was passed (`first.rs`).
    let first_thumbnail = options.thumbnail.as_deref().filter(|_| options.first_save && opened.archive.position(meta::THUMBNAIL).is_none());
    let (bytes, mut notes) = match (first_thumbnail, retype) {
    };
    // An unedited Save As writes the save's time all the same.
    let bytes = match options.modified.as_deref().filter(|_| options.save_as) {
