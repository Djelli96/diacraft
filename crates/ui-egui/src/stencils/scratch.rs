pub struct Scratch {
    session: Session,
    /// What the scratch session calls the stencil.
    stencil: String,
}

impl Scratch {
    /// A session with the stencil file `id` open, as `from`, the window's session, has it open: **its model is taken and the file is not read again** (it was read and
    /// parsed when it was opened, under the roots of the request that opened it, and nothing of the path is looked at now), or `None` when `from` has no stencil file of that id (it was
    /// closed) or no more fit.
    pub fn open_file(id: &str, from: &Session) -> Option<Scratch> {
        let mut session = Session::new();
        session.adopt_file(from, id).then(|| Scratch { session, stencil: id.to_owned() })
    }

    /// A session with the bundled stencil `id` open (it has no file, and is named by its id), or `None` when `id` is none of them or it cannot be opened. **Where `from`, the
    /// window's session, has it open, its model is taken and nothing is read again** (a second read of the crop stencil, then one file of 253 masters, took some 52 MiB); else the bytes the program holds are read,
    /// as `stencil.open` reads them.
    pub fn open_bundled(id: &str, from: &Session) -> Option<Scratch> {
        let row = diacraft_engine::stencil::bundled_rows::find(id)?;
        let mut session = Session::new();
        // The drawing comes first: a new one closes a bundled stencil, as it closes a built-in one.
        session.execute("file.new", &json!({})).ok()?;
        if !session.adopt_bundled(from, row.id) {
            session.execute("stencil.open", &json!({"id": row.id})).ok()?;
        }
        Some(Scratch { session, stencil: row.id.to_owned() })
    }

    /// The figure of `master` of the stencil.
    pub fn figure(&mut self, master: &MasterInfo) -> Option<Figure> {
        figure_in(&mut self.session, Some(&self.stencil), master)
    }
}

