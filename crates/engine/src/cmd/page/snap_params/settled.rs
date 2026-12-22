
/// A read of a page whose index of the shapes and set of targets were made of the document as it is before the edit that will ask it ([`read_before_edit`]), so that the edit's
/// draft can ask it and make nothing in it: the type is what a command that snaps inside its edit takes.
/// The read of `page` that a command snaps on: **the one the session kept** (`Session::kept_snap_page`: the window's reader made its index of the shapes and its targets there,
/// so the command builds none), else a read of its own, which is what a command did before the cache and costs what it did (a cold page). `None` for a page that is not there.
///
/// **Ask it with the document the command has before its edit.** The read has an index of the shapes and a set of targets that are made once, lazily, by whoever asks first, and the
/// session keeps the read for its revision past a command that fails (a batch whose next step does puts the revision back): what was made of a draft of the document that was
/// thrown away would stay in it. A command that snaps inside its own edit, with the draft, takes [`read_before_edit`] instead.
    s.kept_snap_page(page).or_else(|| s.document().and_then(|doc| SnapPage::read(doc, page)).map(Arc::new))
}

/// [`read_for`] for a command that snaps **inside its own edit**, with the draft of the document (a drop snaps the shape it has just made, which the draft holds and the document does
/// not): the page is made ready here, **before the edit, of the document as it is**, for the one query the drop makes (a box, put down, no frame: [`Kind::Box`], moving nothing the
    let read = read_for(s, page)?;
    if let Some(doc) = s.document() {
        make_ready(doc, &read, &SnapSettings::of(doc), &[], Kind::Box { framed: false });
    }
    Some(Settled(read))
}
