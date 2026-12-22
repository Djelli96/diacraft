    work.step_cap = limits.max_write_steps;
    work.byte_cap = limits.max_write_bytes;
    // The forms of an earlier ODF version the save writes in 1.4's: worked out once, before anything is written.
    crate::ext::odf14::prepare(doc, work)?;
    if let Some(thumbnail) = &options.thumbnail {
    }
    // The one rule a save across calls too: what this writer refuses of the drawing it is given, before anything is made.
    let slots = document::slot_pages(doc);
    if slots.is_empty() {
        index.set_page_id(0, plan.first_page_id);
    } else {
        for (at, page) in slots.iter().enumerate() {
            index.set_page_id(at, page.id);
        }
    }
    // What the file carries of the VSDX data is made from the whole model, and the splice is handed the model with that data taken out of the document, its pages and its styles: it compares them with the
    // package it reads, which holds none of it (the shapes keep theirs: a new shape's tier 2 is made from them).
    work.built = Some(Arc::new(crate::ext::items::build(doc, options.drop_macros)?));
    let model = strip_carried(plan.model(doc));
    let stamped = options.content_unchanged;
    let splice = WriteOptions {
        // Held thumbnails are in the package already when the content is as it was read; otherwise the one passed is written, as an edited save does (a first save of a package that has none
        // writes it even when there is nothing to splice).
        thumbnail: if stamped { None } else { options.thumbnail.clone() },
        first_save: true,
        drop_macros: options.drop_macros,
        drop_objects: options.drop_objects,
        variant: None,
        form: None,
        content_unchanged: false,
        // The dates are the model's, which the caller sets: this splice makes a package of the model and is no save of a file.
        modified: None,
        save_as: false,
        pattern_tiles: options.pattern_tiles.clone(),
        group_figures: std::sync::Arc::clone(&options.group_figures),
        hidden_text: std::sync::Arc::clone(&options.hidden_text),
        group_sides: std::sync::Arc::clone(&options.group_sides),
        shown_effects: std::sync::Arc::clone(&options.shown_effects),
        shown_effects_before: std::sync::Arc::clone(&options.shown_effects_before),
    };
    work.keep_meta = stamped;
    work.model_path = true;
    let first_work = work.clone();
        let after_first = work.clone();
        *work = first_work;
        work.carry_consumed(&after_first);
        work.formats = formats;
        work.outline_known = Some(chosen);
                let attempt = std::mem::replace(work, after_first);
                work.carry_consumed(&attempt);
            }
    // **The next save is given the caller's drawing, not the copy spliced here**: the copy's pages lack what DiaCraft's document file carries of them, which a read of the file gives
    // back, so the index holds the caller's pages as the pages saved, and the caller's drawing saved again into the file is no edit.
    written.index.hold_pages_of(given);
    // What the model holds of the document that this save does not write: the pieces of the containers a part has no place for, the fill images, and the styles of the shapes' own families
    // (the shapes' own automatic styles are written with the shapes; the layers are written), and, by its kind, a piece whose prefixes nothing binds where it would go.
    if doc.ext.get().is_some() {
        let (images, own_styles) = document::unwritten(doc, &work.text_names_written, &work.graphic_remainders_written);
        let (definitions, styles) = (images.saturating_add(left.definitions), own_styles.saturating_add(left.styles));
        let (layers, containers) = (left.layers, left.containers);
        if definitions > 0 || layers > 0 || styles > 0 || containers > 0 {
            written.notes.push(SaveNote::DocumentDataUnwritten { definitions, layers, styles, containers });
        }
    }
    // What the file carries of the VSDX data, for the note: the classes of it, whether some is in the document file and the folder, and a macro project or objects that ride as bytes.
    if let Some(items) = work.built.take() {
        let shapes = work.carried_shapes > 0;
        let mut classes: Vec<&'static str> = Vec::new();
        if shapes {
            classes.push("shape data");
        }
        classes.extend(items.classes.iter().copied());
        if !classes.is_empty() {
            let document_level = items.classes.iter().any(|c| *c != "shape data");
            written.notes.push(SaveNote::Carried { classes, document_level, macros: items.macros, objects: items.objects });
        }
        if !items.macros_dropped.is_empty() {
            written.notes.push(SaveNote::MacroProjectLeftOut { parts: items.macros_dropped.len() });
        }
    }
        written.notes.push(SaveNote::SignatureStale);
    }
    // The model writer has no file to compare with: the drawing is written whole, and `edited` says only that the bookkeeping is the edited save's.
    written.edited = !stamped;
    written.work = work.clone();
