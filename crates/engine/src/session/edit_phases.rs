        // The cells that read masters and styles by a name the edit gave another reading are worked out in the step of the edit (gap F40), before the groups are fitted to what
        // that moved.
        // The fields that read a cell the edit changed, of another shape too (the length of a line glued to a shape that moved), show what it is now, in the step of the edit
        // Before the lists are laid out and the groups fitted, which a longer text can change.
        let shown = next.clone();
        // The classifier lists whose own size or header, or whose items' heights, the edit changed are laid out in the step of the edit.
        // The groups a changed member is in are the box of their members again, in the step of the edit.
        // A group that cannot be fitted is left and said, whether or not the file holds it (the `.odg` writer writes a group whose frame is not the box of its
        self.keep_left((refit.left, refit.unlisted));
        // The refit works cells out too, so the calls dropped are taken after it.
        // What the session holds, with the edit: the count is kept, and the edit adds what it copied. Past the figure the oldest undo steps make room, and an edit that cannot be
        // made to fit is refused with nothing changed ([`held::plan`]).
                // **A refusal that the document a pending stamp keeps may be the cause of** (the drawing and its history fit, and the document that the drawing was read as, which nothing but
                // the stamp holds, is what passes the figure): the stamp is made now, which lets go of the document, and the edit is judged again without it. A drawing is not refused an edit
                // because it was read from a foreign file and saved. A stamp that does not fit beside what the process holds is none for good, which a model writer reads as edited.
                let _ = self.content_stamp();
                if let Some(state) = self.state.as_mut() {
                    state.note_read(false);
                }
            }
            Err(refused) => return Err(refused),
        };
        // The figure admits the edit; a drawing that saves as `.diacraft` is judged by that save besides, so that what is allowed can be saved ([`saveable`]).
