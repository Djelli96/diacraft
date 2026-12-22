    /// The file's path and bytes, shared by every snapshot of this state: `None` for a document made by `file.new`, and until
    /// it is first saved. A save replaces it with the file it wrote.
    /// The document that the file (or, for a document never saved, the blank document `file.new` made) holds: the drawing is **unsaved** when
    /// the document is not this very allocation. Compared by pointer, so an edit and its undo are clean again, and no pass over the document
    /// is made to know (gaps F2).
    /// The document as reading `source`'s bytes gives it: the model a save compares the document with, to write what changed and keep the
    /// rest. `None` with no `source`.
    /// The **high-water mark** of shape `ID`s, by page: the highest `ID` the session has given to a shape on the page (a drop, a connector). An
    /// `ID` that has been a shape's is not given again, though the shape was deleted or its drop undone: a formula that named it does
    /// not come to name another shape, and the writer does not meet a new shape where the file had a picture. Taken with the `ID`s in the
    /// What Paste as Hyperlink last made a link to, and how often in a row (`edit.paste_hyperlink`): the next link to the same goes a step further. It goes with
    /// the document, as the clipboard does.
    /// once, and the characters of the strings. It is kept by what each edit adds and what each step let go of frees, so that no edit counts the drawing whole; it moves with the
    /// document and the history (a failed command puts it back with them), and an undo or a redo leaves it as it is (the documents are the same).
    /// What the count was when the file was opened: the drawing as the reader made it, which the file's own hold ([`OpenFile::held_bytes`]) holds already, by the reader's price. The
    /// session's hold is what the count has grown by since (edits, steps, the model a save keeps), so that the process counts the model once. `0` for a drawing that no file made.
    /// What the model a save keeps (the baseline) holds that the drawing and its steps do not: a second model that shares nothing with them, made by the save and held until the next one.
    /// It is in the count and in the process's ledger (a read of another file must leave room for it), and the figure of an edit is **that much more**: the figure is what the drawing
    /// and its steps may hold, and a drawing is not refused a shape because it was saved. `0` before a save (the baseline is then the document that was opened).
    /// Whether the count above includes the document a pending content stamp keeps (the drawing as it was read from a foreign file, [`crate::file::ContentStamp`]): it is a document the
    /// session holds beside the others, and the stamp lets go of it when it is made, which the count has not been told ([`State::note_read`]).
}

impl State {
    /// Whether the file holds less than the drawing: the document is not the one it was written from, or the file, a scene of one page, holds no other page of it ([`OpenFile::lacks_pages`]).
        !Arc::ptr_eq(&self.doc, &self.clean) || self.source.as_ref().is_some_and(OpenFile::lacks_pages)
    }

    /// Notes whether the document the stamp keeps is still kept (`kept`): when it was counted and the stamp has been made since, it was let go of and the count has not taken from it what that
    /// freed, so it may be more than what is held, and is made again, whole, when it passes the figure.
        if self.read_counted && !kept {
            self.read_counted = false;
            self.held.drifted = true;
        }
    }
}
