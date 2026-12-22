    // A drawing that came from a flat file (`.fodg`) is **saved in place as a flat file**: `file.save` writes the file's own form, whatever the file
    // is called. **A Save As is another matter**: it writes the drawing from the model, as a `.diacraft` file, an `.odg` package or a VSDX type, as for any
    // drawing, and the flat file is left as it is. A `.fodg` is never a Save As target (below), and a flat document is never written under another name or the name of an `.odg`.
    let flat = s.source().is_some_and(OpenFile::is_flat);
    // A new drawing, or one made from a template, has no file of its own (and keeps no template's bytes, NP10): nothing it is saved to is "its own file".
    let own = s.source().filter(|f| f.is_named()).map(|f| (f.path().to_path_buf(), f.target().to_path_buf(), f.stamp()));
    let target = settled_target(s, cmd, path, own.as_ref().map(|(own_path, resolved, _)| (own_path.as_path(), resolved.as_path())))?;
    // Save As does not offer `.fodg`: judged on the file that would be written, as the other extensions are.
    if by_extension && target.extension().and_then(|e| e.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("fodg")) {
        return Err(bad(cmd, crate::odgfile::FODG_NOT_OFFERED));
    }
    // name of the file it is saved over (the bytes decided what it is when it was opened, 1.2), and Save As goes by the extension. A refusal is in words, before anything is made.
    let working = s.source().and_then(OpenFile::format);
    let stencil = s.is_stencil();
    let wanted = match s.source().and_then(OpenFile::native) {
        Some(native) if !by_extension => Target::Diacraft(native.kind()),
        _ => Target::of_path(&target),
    };
    // `a.odg`, or an `.odg` called `a.diacraft`, would turn the file into another format by its name. (Save As is the way to change the format, and names it.)
    let wanted = match (by_extension, working, wanted) {
        (false, Some(FileFormat::Vsdx), Target::Diacraft(_) | Target::Odg(_) | Target::Drawio | Target::DrawioImage(_) | Target::Excalidraw)
        | (false, Some(FileFormat::Odg), Target::Diacraft(_) | Target::Vsdx(_) | Target::Drawio | Target::DrawioImage(_) | Target::Excalidraw)
        | (false, Some(FileFormat::Drawio), Target::Diacraft(_) | Target::Vsdx(_) | Target::Odg(_) | Target::Excalidraw)
        | (false, Some(FileFormat::Excalidraw), Target::Diacraft(_) | Target::Vsdx(_) | Target::Odg(_) | Target::Drawio | Target::DrawioImage(_)) => {
            Target::Other
        }
        _ => wanted,
    };
    if form.page.is_some() && wanted != Target::Excalidraw {
        return Err(bad(cmd, "`page` is for an .excalidraw file, which holds one page: every other type holds every page of the drawing"));
    }
    // (A flat file is saved as it is by `file.save`, whatever it is called: its own file is not named for a type. A Save As goes by the table, but a flat file is **no package to splice into**:
    // an `.odg` or `.otg` that it is saved as is written from the model, as for a drawing that has no `.odg` of its own.)
    let route = match save_path(working, stencil, wanted) {
        _ if flat && !by_extension => SavePath::OdgSplice(diacraft_odg::Variant::Drawing),
        SavePath::OdgSplice(variant) if flat => SavePath::OdgModel(variant),
        other => other,
    };
        SavePath::OdgSplice(kind)
            if by_extension
                && !options.is_empty()
                && s.document().is_some_and(|doc| {
                    let earlier = s.source().and_then(OpenFile::odg).map(|state| state.left_out().asked).unwrap_or_default();
                    let new = Options {
                        drop_macros: options.drop_macros && !earlier.drop_macros,
                        drop_objects: options.drop_objects && !earlier.drop_objects,
                    };
                    across::dropped::odg_leaves_out(doc, new).unwrap_or(false)
                }) =>
        {
            SavePath::OdgModel(kind)
        }
        other => other,
    };
    let named = match route {
        SavePath::Refused(why) => return Err(refused_save(cmd, why, by_extension)),
        // A `.diacraft` drawing saved as a VSDX type is written from the model alone (`write_with(doc, None, ..)`): a `.diacraft` file keeps no VSDX file to write into.
            Target::Vsdx(named) => Some(named),
            _ => return Err(internal(cmd, "a save from the model to a type that is no VSDX type")),
        },
        SavePath::VsdxSplice(named) => Some(named),
        SavePath::Native(_) | SavePath::OdgSplice(_) | SavePath::OdgModel(_) | SavePath::DrawioModel | SavePath::ExcalidrawModel => None,
    };
    {
        return Err(changed_on_disk(
            cmd,
            "the file on the disk has been changed by something else since this drawing was opened or last saved, so it was not replaced; \
             save again with `force` to replace it, or save as another file",
        ));
    }
    let time = save_time(s, by_extension);
    let named = match route {
        // Every page as a draw.io file, from the model: the form is the Save As's, or for a Save the one the file has.
        SavePath::DrawioModel => {
            let asked = drawio::Asked { by_extension, options, compressed: form.compressed, time };
        }
        // One page as a scene, from the model: the page is the Save As's, or for a Save the one the file has.
        SavePath::ExcalidrawModel => {
            let asked = excalidraw::Asked { by_extension, page: form.page, options, time };
        }
        _ => named.ok_or_else(|| internal(cmd, "a save of a VSDX file with no type"))?,
    };
    // is given to a splice without it, as is the baseline it is compared with. Otherwise an edit rewrites DiaCraft's part from the drawing and puts the object's file in it a second time.
    let natively: Arc<[Arc<str>]> = if from_model { Arc::default() } else { source.as_ref().map(|f| Arc::clone(f.natively())).unwrap_or_default() };
    let content_unchanged = from_model && s.content_unchanged() == Some(true);
    // **What a Save As left out stays out of every save into the file it wrote**: `earlier` is what the file lacks already, and `asked` what it will lack when this save is
    // written. A file written from the model has no earlier, and a file the drawing was read from has none.
    let earlier = if from_model { Options::default() } else { source.as_ref().map(OpenFile::asked).unwrap_or_default() };
    let asked = earlier.union(options);
    // Whether the type written holds a macro project: the type a Save As names, and for a Save the type the file has.
    let macro_enabled = if by_extension {
        named.macro_enabled
    } else {
        source.as_ref().and_then(OpenFile::extension).and_then(Variant::from_extension).map_or(named.macro_enabled, |v| v.macro_enabled)
    };
    // `recalc_document` stays false: no command changes geometry without recomputing what depends on it yet (revisit when one does).
    // A drawing with no file yet (a new one, or one made from a template: it keeps no file's bytes, NP10) is written as a new document, with times of its own. (A source with no path is the
    // bytes of a template an `.odg` drawing was made from, which no command makes now.)
    // A draw.io file keeps nothing of a VSDX package: a drawing that stands on one is written as a new document, as a drawing with no file is.
    let new_copy = source.as_ref().is_none_or(|f| !f.is_named() || f.format() == Some(FileFormat::Drawio));
    // **A Save with no edit into a file this session wrote writes the bytes the last save wrote**, the program's name in its properties included: the model writer keeps the
        now: s.now(),
        recalc_document: false,
        drop_macros: asked.drop_macros,
        new_copy,
        content_unchanged,
        resave_unedited,
        save_as: by_extension,
    };
    // The modified time the drawing holds before the save, to see whether the file it writes holds another.
    let held_time = doc.props.modified.clone();
        }
        // The crossing refuses what the plain visit refuses, by the `.odg` writer's own rule.
    } else {
        // A save into a file that lacks what a Save As left out: the writer is given the drawing as it was given then (`across::dropped`).
    // **Background pages first**: a drawing with no file to splice into (a new one, and one written from the model alone) and a Save As, which writes a
    // file of its own, list every background page before every foreground one, as all 70 files of the corpus that hold both kinds do. A drawing a session makes keeps them so and is
    // not touched; the drawing of a file that has another order is put in order here, and **becomes the order the file holds** below, so that the next save compares the same order (no undo step).
    // A Save into the drawing's own file changes only what was edited, and keeps the order the file has.
    // **A whole-shape glue of plain places is given its formulas by a save that writes the file again**. The application drops a whole-shape `Connect` row whose
    // end cells hold no glue formula, and a connector pasted from a draw.io diagram or copied from an `.odg` drawing holds plain places there. A save into the file after a change, and any Save As,
    // give the ends of a connector of DiaCraft's the cells that a save across gives them (another program's own ends are kept), on every page. **A Save As also gives a connector of
    // DiaCraft's that lacks them the cells that make it one the application routes**, which a Save into the file does not give.
    // The cells **become the drawing's**, like the order above (no undo step), so that the next save compares the file with a drawing that holds them. A Save with no change writes
    // the pages as they were read. (A save from the model dresses its own copy below.)
    let settled_glue = dressed.is_some();
    let settled: Arc<Document> = dressed.map(Arc::new).unwrap_or(settled);
    // Both VSDX writers and their read-back check use the same portable text frame. An unedited Save into the original file keeps its pages.
    let rewrite_pages = original.is_none() || by_extension || s.is_dirty();
    let labels = across::connector_text::for_vsdx(&settled, rewrite_pages).map_err(|why| failed(cmd, why))?;
    // **A save across**: a drawing that stands on an `.odg` takes the package data of that file as it is now (as a save as `.diacraft` does), and the model writer is given the drawing
    // as the other format needs it: the objects left out when asked, and the picture box of a picture an `.odg` held (`across::onto`).
    // The drawing a Save As that leaves something out puts what it left out back on (`across::dropped::restore`): the drawing as the writer was given it, with the package data of the `.odg` it stands on
