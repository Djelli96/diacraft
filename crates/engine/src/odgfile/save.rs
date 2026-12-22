use super::flatten::{Flattened, flatten, flatten_model, shown_effects};

/// Test seams of a save (CodeRabbit s3-04 #7): how many fill tiles it drew, and a smaller memory it may hold than the writer's.
#[cfg(test)]
pub(crate) mod seam {
    use std::cell::Cell;

    thread_local! {
        pub(crate) static TILES_DRAWN: Cell<usize> = const { Cell::new(0) };
        pub(crate) static MEMORY: Cell<Option<u64>> = const { Cell::new(None) };
    }
}

    #[cfg(test)]
    if let Some(less) = seam::MEMORY.get() {
        return less;
    }
    options.limits.max_write_memory
}
        #[cfg(test)]
        seam::TILES_DRAWN.set(seam::TILES_DRAWN.get().saturating_add(1));
    /// The notes of the save, each `{class, words, ..}` (`note.rs`, design decision 8): what a LibreOffice save would drop of what the drawing holds. Empty when
    /// What the file carries of the other format's data, and the digital signatures that no longer match it (the design's 5.6): a structured field, never a warning. Empty for a save into
    /// a file the drawing stands on, whose notes are as they were.
/// What a refusal tells a person to do, after the cause: take the change back, or **save the drawing as a `.diacraft` file**, which holds all the drawing does (Save As writes a
/// drawing of an `.odg` as `.diacraft` and as a VSDX type so the words that said an `.odg` is saved only as an `.odg` "until saving in other formats is
/// written" were stale, for a flat file). Save into the file is still an `.odg`.
/// way, which a flat drawing has since Save As writes it as a `.diacraft` file: that holds all the drawing does, so what the flat writer refuses is written there.
/// redo gives the drawing the file has (the undo of a saved `theme.apply` is taken out of the file; this is for what cannot be).
/// `beside` is what the engine holds beside the drawing. `ask` is the kind of document the save is to write when it is not the kind the package says it is (an `.otg` saved as a drawing is `Some(Variant::Drawing)`, and a
/// drawing saved as a template is `Some(Variant::Template)`): the writer changes the media type in the two places it is stated, and nothing else of the package. `None` keeps the kind
/// the package has, as every save did.
    let mut options = WriteOptions::default();
    // What the engine holds beside the drawing is memory the save may not use: the writer's gate counts the model and the file, and not that.
    let max = save_memory(&options);
    let sources = state.flattened().sources();
    let mut walked = 0;
    let before = held_beside(doc, doc, history, state.saved_pages(), &sources, max, &mut walked);
    if before >= max {
        return Err(failed(cmd, memory_words(before, max)));
    }
    // **What the save that wrote the file from the model left out is left out of every save into it** (`LeftOut`): the drawing keeps it and the file never held it, so the drawing
    // given whole differs from the file in what no save of it writes, and the save after the first, with no edit, was refused or counted as a change. DiaCraft's own skeleton (a drawing made from a
    // built-in template, `save_model`), and what the Save As was asked to leave out: the embedded objects here, the macro project by the writer (`WriteOptions::drop_macros`). A drawing read from
    // a file left nothing out, and is given as it is.
    // **A Save As is asked what to leave out, too** (a Save As from an `.odg` to another `.odg` ignored `drop_macros` and `drop_objects`): what the file was written without and what this
    // save is asked to leave out are both left out of the file it writes, and of every save into it after.
    let left_out = super::LeftOut { asked: state.left_out().asked.union(choice), ..state.left_out() };
    let bare = if left_out.skeleton { super::skeleton::without_skeleton(doc) } else { None };
    // **The objects the model writer wrote as object frames ride no more**: the file holds each once, as the frame's `Object N`, and the drawing, which still holds the VSDX embedding, is given
    // without it, as the model writer was given what it carried: a save of it with no edit is then no edit, and an edit does not write the object a second time under DiaCraft's own folder.
    let base: &Document = carried.as_ref().unwrap_or(base);
    let flat = flatten(base, aligned.as_ref().unwrap_or(state.index()), state.flattened(), room, flat_file)
    // The tiles are drawn once the save has room to hold what it must (CodeRabbit s3-04 #7): a save refused for memory draws none.
    options.pattern_tiles = pattern_tiles(doc);
    let mut warnings = flat.notes;
    warnings.extend(drawn.iter().flat_map(|(_, failed)| crate::picture_standin::odg_words(failed)));
    // A drawing with no file yet is saved for the first time (`OpenFile::is_named`), and R25 lists the thumbnail among the parts of a new drawing: its package, made
    // by DiaCraft or taken from a template, has none, so the picture is rendered and written even when nothing was changed. A drawing that has a file is
    // not: its save that is no edit is the file's own bytes, whatever the session says of changes.
    let first_save = !source.is_named();
    let thumbnail = if wants_thumbnail(dirty, first_save, flat_file) {
        match thumbnail(doc) {
    } else {
        None
    };
    let original = OriginalPackage { bytes: source.bytes(), index: state.index() };
    options.first_save = first_save;
    options.thumbnail = thumbnail;
    options.variant = ask;
    options.save_as = save_as;
    options.drop_macros = left_out.asked.drop_macros;
    options.modified = modified.cloned();
    options.group_figures = std::sync::Arc::clone(&flat.figures);
    options.hidden_text = std::sync::Arc::clone(&flat.hidden_text);
    options.group_sides = std::sync::Arc::clone(&flat.group_sides);
    options.shown_effects = std::sync::Arc::clone(&flat.shown_effects);
    // What the shapes showed when the file was read or saved: a theme that changed since changes what a shape shows and none of its cells. It is held beside the drawing as what
    // they show now is, in what that left.
    let shown_before = baseline.map(|read_as| shown_effects(read_as, max.saturating_sub(held))).transpose();
    let (shown_before, bytes) = shown_before.map_err(|words| failed(cmd, refused_words(&words, flat_file)))?.unwrap_or_default();
    options.shown_effects_before = shown_before;
    let held = held.saturating_add(bytes);
    options.limits.max_write_memory = max.saturating_sub(held);
    let written = write_with(to_write, Some(&original), &options).map_err(|e| refusal(cmd, &e, held, max, flat_file))?;
    // **The check after the save**: the file is read back as an Open reads it and compared with the drawing the save was made from, as a save from the model is.
    // What the splice carries from the file byte for byte reads back as it was read, so it is no difference; a macro project left out at this save or an earlier one is the person's choice.
    let said = what_the_save_said(&written, to_write);
    let shown = (&options.shown_effects, &options.shown_effects_before);
    let (checked, rewritten) =
        crate::check::check_odg_splice(base, baseline, (state.rewritten(), &said), &written.bytes, left_out.asked.drop_macros, shown);
    // What a LibreOffice save would drop of the drawing as the file now holds it (the copy the writer was given), which a person is told once and a program is told always.
    let mut words =
        crate::shown(&format!("the drawing could not be saved: {}.", cause.trim_end_matches('.')), MOST_SHOWN.saturating_sub(MODEL_WAY_OUT.len()));
    words.push_str(MODEL_WAY_OUT);
    words
/// The bytes of `doc` as an `.odg` (`Variant::Drawing`) or `.otg` (`Variant::Template`) **written from the model alone** (the design's 4.1): the drawing's working file is a
/// **The bookkeeping follows the content stamp, and never the dirty flag** (the design's 4.4; a reopen does not keep the flag): while the model is what it was when it was read from a foreign
    let mut options = WriteOptions::default();
    let max = save_memory(&options);
    let history = s.history();
    let mut walked = 0;
    let before = held_beside(doc, doc, history, &[], &[], max, &mut walked);
    if before >= max {
        return Err(failed(cmd, memory_words(before, max)));
    }
    let bare = super::skeleton::without_skeleton(doc);
    let flat = flatten_model(base, &Flattened::default(), room).map_err(|words| failed(cmd, model_refused_words(&words)))?;
    options.pattern_tiles = pattern_tiles(doc);
    let mut warnings = flat.notes;
    // The thumbnail is rendered when the content is not what a file held (or no file did): the stamp decides, never the dirty flag.
    let thumbnail = if content_unchanged {
        None
    } else {
        match thumbnail(doc) {
    };
    options.content_unchanged = content_unchanged;
    options.thumbnail = thumbnail;
    options.variant = Some(variant);
    options.drop_macros = choice.drop_macros;
    options.group_figures = std::sync::Arc::clone(&flat.figures);
    options.hidden_text = std::sync::Arc::clone(&flat.hidden_text);
    options.group_sides = std::sync::Arc::clone(&flat.group_sides);
    options.shown_effects = std::sync::Arc::clone(&flat.shown_effects);
    // What the shapes showed when the drawing was last read or saved: a bevel it no longer takes from its theme, master or style is turned off in the element a file gave it.
    let read_as = s.save_inputs().and_then(|inputs| inputs.baseline);
    let shown_before = read_as.as_deref().map(|read_as| shown_effects(read_as, max.saturating_sub(held))).transpose();
    let (shown_before, bytes) = shown_before.map_err(|words| failed(cmd, model_refused_words(&words)))?.unwrap_or_default();
    options.shown_effects_before = shown_before;
    let held = held.saturating_add(bytes);
    options.limits.max_write_memory = max.saturating_sub(held);
    let written = write_with(to_write, None, &options).map_err(|e| model_refusal(cmd, &e, held, max))?;
    // What the file carries is the save result's `carried` field, never a warning (the design's 5.6; ODF decision 8): the writer's notes of it, and of the signatures, are the field's.
    let is_carried = |note: &&diacraft_odg::SaveNote| matches!(note, diacraft_odg::SaveNote::Carried { .. } | diacraft_odg::SaveNote::SignatureStale);
    warnings.extend(written.notes.iter().filter(|note| !is_carried(note)).map(ToString::to_string));
    let signatures = if written.notes.contains(&diacraft_odg::SaveNote::SignatureStale) {
    let carried = across::carried_into_odg(to_write, &written.notes, signatures);
    let macros_dropped = written
        .notes
    // **The check after the save**: the file is read back as an Open reads it, and compared with the drawing the writer was given before its shapes were flattened to what a shape of an
    // `.odg` is (so that what the flattening gave up, a link to a style sheet, is what the check sees).
    let mut checked = crate::check::check_odg(base, &written.bytes, choice.drop_macros, (&options.shown_effects, &options.shown_effects_before));
    // A form of an earlier ODF version written in 1.4's: DiaCraft's read gives the source's back, and the card says it in the values group, as the allowances are.
    let checked = Some(checked);
/// hold, never what is left of it once the engine's share is taken (a refusal that said "more than 0 bytes" told a person nothing). It has its own way out,
/// which is not the undo of a change.
        words.push_str(&format!(
            ": the drawing and the file read again beside it, and about {} MiB that the engine keeps beside them (the earlier versions of the drawing that undo \
             keeps, and what the last save was given). A small change after undoing the big one drops the versions undone; opening the file again drops them all, \
             and the changes not saved",
            mib(held)
        ));
    } else {
        words.push_str(" (the drawing and the file read again beside it)");
    }
    words.push('.');
    crate::shown(&words, MOST_SHOWN)
}

/// with no name that has data cannot be saved into the file as it is. The cause is the group's, not the last change: a second save, a save after another shape was moved and an undo of that
/// move all leave it as it was, so the way out of every other refusal, "Undo the change (edit.undo) to save", sent a person to take back what they had not done. The words say what the
/// group is, and three ways out that hold whatever was done last: name it, put its data on a shape beside it, or Save As a `.diacraft` file, which holds it. The first words of the message
/// are what the window shows (it cuts a refusal at 300 characters), so the group comes first and the whole is 296 characters for a page called `Page-1`. A flat file has no such words: its writer raises `WriteError::FlatGroup` for a group's data (
/// the arm of [`refusal`] below), never `Group`.
/// picture of what the counts drew, cut at a point the drawing sets.
pub(crate) fn thumbnail(doc: &Document) -> Result<Vec<u8>, String> {
    thumbnail_with(doc, Limits::preview(), thumbnail_clock())
}

/// The clock the picture is drawn against: the machine's, or in a test the one the test gave its thread (`tests::with_clock`).
fn thumbnail_clock() -> Clock {
    #[cfg(test)]
    if let Some(clock) = tests::CLOCK.with(|c| c.borrow().clone()) {
        return clock;
    }
    Clock::system()
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    thread_local! {
        /// The clock the thumbnails of this thread are drawn against, while a test holds one (`with_clock`): a save made inside it reads no other.
        pub(super) static CLOCK: std::cell::RefCell<Option<Clock>> = const { std::cell::RefCell::new(None) };
    }

    /// Runs `f` with the thumbnails of this thread drawn against `clock`, and puts the machine's clock back after.
    fn with_clock<T>(clock: Clock, f: impl FnOnce() -> T) -> T {
        CLOCK.with(|c| *c.borrow_mut() = Some(clock));
        let out = f();
        CLOCK.with(|c| *c.borrow_mut() = None);
    /// work, never of time: the same drawing saved with a clock for which every deadline has passed gives the file it gives with the machine's clock. (Drawn within the window's
    /// limits, the frame stopped at its first look at the clock and the picture was the bare paper.)
        let s = labelled_boxes();
        let doc = Arc::new(s.document().unwrap().clone());
        let odg = || save_model("file.save_as", &s, &doc, Variant::Drawing, Options::default()).unwrap();
        let (plain, late) = (odg(), with_clock(past_every_deadline(), odg));
        let native = || crate::nativefile::save::save("file.save_as", &s, &doc, None, diacraft_native::Kind::Drawing, true, None).unwrap();
        let (plain, late) = (native(), with_clock(past_every_deadline(), native));
    /// The hostile drawing: the same long text in three hundred boxes is five million glyphs to paint (laid out once). Drawn by the clock, the picture stopped
    /// wherever the machine's speed left it, and with no time limit it took thirteen seconds for two thousand boxes. **The picture of a save is cut by its work, at
    /// the box the drawing sets, within the preview's budget**: the same bytes with every deadline passed, and the frame says what the budget left out.
        let s = the_same_long_text_in(300);
        let odg = || save_model("file.save_as", &s, &doc, Variant::Drawing, Options::default()).unwrap();
        let (plain, late) = (odg(), with_clock(past_every_deadline(), odg));
        let native = || crate::nativefile::save::save("file.save_as", &s, &doc, None, diacraft_native::Kind::Drawing, true, None).unwrap();
        assert!(native().bytes == with_clock(past_every_deadline(), native).bytes, "the .diacraft is the same file");
    }

    /// The clock a test gives its thread is the one the picture is drawn against: within the window's limits, which hold times, the picture drawn with every deadline passed is
        let s = labelled_boxes();
        let doc = s.document().unwrap();
        let window = |clock: Clock| thumbnail_with(doc, Limits::default(), clock).unwrap();
        assert_ne!(window(Clock::system()), window(past_every_deadline()));
        // And the clock the picture of a save is drawn against is the one the thread holds.
        assert_ne!(window(Clock::system()), with_clock(past_every_deadline(), || window(thumbnail_clock())));
            let (width, height) = size_of(&thumbnail(s.document().unwrap()).unwrap());
        let first = size_of(&thumbnail(s.document().unwrap()).unwrap());
        let second = size_of(&thumbnail(s.document().unwrap()).unwrap());
        assert_eq!(size_of(&thumbnail(s.document().unwrap()).unwrap()), first);
    }

    /// The words of a render that fails say what is true of the save: on a first save nothing was written (there was nothing to renew),
    /// and on any other the file's own picture was kept; neither says what the other does, and both give the cause.
}
