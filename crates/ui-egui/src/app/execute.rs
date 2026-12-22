        // Something done takes away the notice it follows (`notice.rs`), before what this command says itself is put in its place.
        if result.is_ok() {
            #[cfg(not(target_arch = "wasm32"))]
            if matches!(id, "file.save" | "file.save_as") && !self.session().is_dirty() {
                self.retire_recovery();
            }
            self.notice_after_command(id);
        // What a picture inserted by the window command, or a change of the Org Chart tab, says of itself goes in the place of the notice the command took away.
        if matches!(id, "window.insertPicture" | "window.orgChartDo" | "window.dropFiles") {
            self.say_picture_note();
        }
        // So does what Change Shape left as it was, what Align's move locks held, what a group's lock kept in it, and why Auto Align left a selection.
        if matches!(
            id,
            "arrange.changeShape"
                | "arrange.align"
                | "arrange.convert_to_group"
                | "arrange.remove_from_group"
                | "operations.updateAlignmentBox"
                | "window.autoAlign"
                | "window.autoAlignAndSpace"
        ) && let Some(note) = self.ui.change_note.take()
        {
            self.set_notice(&note);
        }
        // So does why Feedback opened nothing (`help/feedback.rs`).
        if id == "app.feedback"
            && let Some(note) = self.ui.help.said.take()
        {
            self.set_notice(&note);
        }
        if id == "window.connectionPointsDo"
            && let Some(note) = self.ui.points_note.take()
        {
            self.set_notice(&note);
        }
        // The `SETF` calls an edit dropped past the caps ("dropped with a note") are said in the status bar, in the words the engine puts in the answer's notes: a person
        // who typed a call that sets itself off sees that it stopped, and why.
            self.set_notice(&diacraft_engine::setf_dropped_words(dropped));
        }
        // What a command warns of on a drawing saved as an `.odg` (a shape or a connector the `.odg` save does not write yet) is in the status bar, where the
        // save's own refusal would show it too late.
            && let Some(warning) = value.get("warnings").and_then(Value::as_array).and_then(|w| w.first()).and_then(Value::as_str)
        {
            self.set_drawing_notice(warning);
        }
        // A move that left a member or a callout a GUARD holds where it was says which, in the status bar: a person who dragged a container sees why
        // a shape stayed behind.
            && value.get("left").is_some()
            && let Some(note) =
                value.get("notes").and_then(Value::as_array).and_then(|notes| notes.iter().filter_map(Value::as_str).find(|n| n.contains("GUARD")))
        {
            self.set_notice(note);
        }
        // A command a lock made pass over a shape (a move a shape's move locks held: a drag, an arrow key, Size & Position, Align; and every route of the other
        // Protection locks: a resize, a flip, a turn, a delete, a cut, a format, an ungroup) says why in the status bar, in the engine's words, once the
        // outermost command has ended: the window holds no rule of its own. A command a lock refused whole is no `Ok` answer but an error: its words
        // are shown by the caller, as for any refusal, with the selection kept and no dialog.
            && let Some(says) = value.get("says").and_then(Value::as_str)
        {
            self.set_notice(says);
            self.ui.lock_note = Some(says.to_owned());
        }
            && let Some(says) = value.get("says").and_then(Value::as_str)
        {
            self.set_drawing_notice(says);
        }
        // What the follow rules of the garden and panel said of an edit, in the status bar (`follow_notice.rs`).
            self.set_notice(&format!("internal error in `{cmd}`: {msg} (the document was left as it was; please report this bug)"));
        }
            self.began_new_drawing(value);
        }
        // An Undo of a Delete or a Cut selects again what was selected for it, whatever route it came by.
        }
        // A copy of a page is the page on view (Duplicate This Page; the page tab's Duplicate): the way a page chosen by its tab is.
            && let Some(copy) = value.get("id").and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok())
        {
            self.ui.page = Some(copy);
        }
            let from = params.get("path").and_then(Value::as_str).map(std::path::Path::new);
            self.began_opened_drawing(value, from);
        }
        // The View settings are the drawing's: a command that changed its windows part (a box turned, an undo of one, a batch, a program's
        // `window.settings.set`) has the window show what the drawing shows now.
        self.followed_window_settings();
