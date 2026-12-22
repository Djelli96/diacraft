    // **A drawing written from the model has the page names the program that opens a VSDX file keeps**: an `.odg`'s `page1` and a name two pages have are given the default
    // form (`Page-N`, the lowest N no page has) before the writer is handed the drawing, so that the check after the save compares the file with the drawing it was written from, and the
    // drawing becomes what the file reads as. The `.odg` and `.diacraft` writers keep the names as they are. A save into a file leaves the names the file holds, and its writer gives a page it writes new names.
        let words = (!kept.renamed.is_empty()).then(|| kept.words());
        // The formulas that named a renamed page already name its new name (the writer's rule, `diacraft_vsdx::keep_page_names`: the name is DiaCraft's choice and no formula may read `#REF!`
        // for it). What reads the pages themselves, a cell that gives the page's name (`PAGENAME()`) and a field that shows it, and the cells that read a rewritten name, are worked out as `page.rename`
        // works them out, so that the file holds what the drawing is then. **A field that shows anything else keeps the text the file held** (a page number or a page count a
        // producer cached, a date, a file's name, until `text.update_fields`): the rename is the writer's, and no person edited the drawing. A budget the work does not fit leaves
        // the drawing as it was named, and the save goes on.
        let mut named = kept.doc.clone();
            Ok(()) => {
                crate::draw::fields::refresh_page_name_fields(&mut named, &crate::draw::fields::Env::none());
                named
            }
            Err(_) => kept.doc,
        };
        // A page given a new name is a change of the content: the bookkeeping of an unedited visit is not kept for it.
    };
    // **A language cell of a drawing written from the model is the tag alone**: the files hold `V="fr-FR"` with no formula and no unit, and a cell that holds the string formula
    // `"fr-FR"` is read by the program that opens the file as an error and falls back to a language of its own. The writer is handed the drawing with the cells so written, so that the check after the
    // save compares the file with the drawing it was written from (a formula it did not keep would be a difference), and the drawing becomes what the file reads as. A save into a file writes the
    // cells an edit wrote the same way, and leaves the ones the file holds as they are.
    // **What a stencil file says** (to -3; `stencil_meta`): its title, its masters' prompts and no Quick Shapes, in the copy that is written and never in
    // the drawing. A save into its own file with no change writes that file as it was.
    let written_kind = if by_extension {
        named.kind
    } else {
    };
    // The PNG that stands for each SVG and WebP picture, which the writer writes beside it as DiaCraft's data.
            // The caller's choice, which a frontend asks the person for, and not a failure of the writer.
            WriteError::MacroProject => macros_not_allowed(cmd, format!("the drawing could not be saved: {e}")),
            e => failed(cmd, crate::shown(&format!("the drawing could not be saved: {e}"), 300)),
        })?;
    // **A Save As over the drawing's own file is a save into it**: a data list DiaCraft could not read would be gone from the file, so nothing is written.
        return Err(failed(cmd, format!("the drawing could not be saved: {}", WriteError::UnreadData)));
    }
    // **The check after the save**: the file is compared with the drawing it was written from, by the model the writer read it back as, whether it was written from the
    // the forms it gives a drawing it saves into a file (`Written::as_written`: page names the opening program keeps, language cells as tags); a file written from the model was given these forms above. What
    // a splice carries byte for byte reads back as it was read, so it is no difference. A macro project left out at this save or an earlier one is the person's choice (`asked`), and no loss.
    // Said in words, before the writer's own: the file is saved without the list of stencils that are open (its DiaCraft data is of a later build's).
    let mut said: Vec<String> = Vec::new();
    said.extend(written.warnings.iter().cloned());
    let warnings: Vec<String> = said.iter().take(WARNINGS_SHOWN).cloned().collect();
        "bytes": written.bytes.len(),
        "variant": written.read_back.variant.map(|v| v.extension()),
        "macros_dropped": written.macros_dropped.len(),
        "dirty": false,
        "parts": {
            "kept": written.kept,
            "rewritten": written.rewritten.len(),
            "added": written.added.len(),
            "removed": written.removed.len(),
        },
        "carried": carried.to_json(),
        "checked": checked.to_json(),
        "warnings": warnings,
    // **The drawing keeps what it holds when the check found a difference**: the model the file reads as is then a lesser drawing, and the one in the session is the one that has it all.
    let check_clean = nothing_lost(&checked, true);
    // A save into the file that leaves something out takes the file's reading with it put back unless a difference was found: a check that could not finish found none.
    let may_restore = nothing_lost(&checked, from_model);
    let bytes = std::mem::take(&mut written.bytes);
    // (The copy given to the writer is let go of before the closure takes the drawing: the copy may borrow it.)
    drop(to_write);
    // The writers give an edited file and every Save As the save's time, and leave a Save with no edit the file's own: the drawing takes what the file holds.
    let saved_at = written.document.props.modified.clone();
    let restamp = restamp_of_a_new_time(s, saved_at.as_ref(), held_time.as_ref(), content_unchanged);
    let writer = if from_model { Writer::VsdxModel } else { Writer::VsdxSplice };
    let settle: Settle = Box::new(move |s, file| {
        let adopt = from_model && across::adopts_by_working_file(working, &given) && across::adopts(&written, &given) && check_clean;
        // **A Save As that left something out**: the drawing becomes what the file reads as, with what was left out put back on it (`across::dropped::restore`), when that holds all the
        // drawing did but what was left out, and the file's baseline is the drawing as the writer is given it. A save into the file that left the shapes of objects out gives the same again. **Not when
        // the check found a difference**: the file's reading is then a lesser drawing, and the one in the session is the one that has it all.
        let restored = (!adopt && !asked.is_empty() && (from_model || given.left.shapes > 0) && may_restore && across::came_back(&written))
            .then(|| across::dropped::restore(written.document.clone(), restore_from.as_ref().unwrap_or(&settled), given.left, &written.natively))
            .flatten();
        let file = file
            .with_extension(Some(named.extension()))
            .with_written_here()
            .with_asked(asked)
            .with_natively(across::natively::union(&natively, &written.natively));
        // The drawing the save began with is clean once it is saved; a drawing that was put in order, or given old glue formulas or routable cells, is the drawing in the session from now on (what its file holds).
        let marked = |s: &mut Session, file: OpenFile, baseline: Document| {
            if adopts_what_was_settled {
                s.adopt_saved_with(Document::clone(&settled), file, baseline)
            } else {
                s.mark_saved(&settled, file, baseline)
            }
        };
        // **The drawing becomes what the file reads as** after a save across to VSDX, when that holds everything the drawing did (`across`, "the model after a save across"): the next save into the file
        // is a splice that compares the drawing with the file as it reads, and a drawing that held an `.odg`'s frame where the file holds an embedding would be refused ("a change to the picture of a shape").
        if adopt {
            stencil_meta::adopt(s, written.document, file, stencil.then_some(&*settled));
        } else if let Some(kept) = restored {
            // (The drawing as the writer is given it, of the drawing that is kept: the baseline the next save compares with.)
            match across::dropped::given(&kept, asked, !macro_enabled && asked.drop_macros) {
                Ok((baseline, _)) => {
                    let baseline = baseline.into_owned();
                    s.adopt_saved_with(stencil_meta::for_session(kept, stencil.then_some(&*settled)), file, baseline);
                }
                Err(_) => marked(s, file, written.document),
            }
        } else {
            marked(s, file, written.document);
        }
    });
}

/// Whether the check after a save found that the file holds what the drawing holds: it finished with no class that differs. A check that could not finish says so only when `strict`: a save into the file
/// takes the file's reading as it did before it was checked, when nothing was found to be lost.
fn nothing_lost(checked: &check::Outcome, strict: bool) -> bool {
    match checked {
        check::Outcome::Checked(found) => found.classes.is_empty(),
        check::Outcome::Unchecked(_) => !strict,
    }
}

