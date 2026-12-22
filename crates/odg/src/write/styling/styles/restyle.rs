    // A change of the line's weight changes the width of a marker of DiaCraft's own that the style names (the row: the width is the spread times `S`, which has the
    // weight in it); a marker of another make, or one the style does not name itself, keeps the width the file gives it.
    if let Some(i) = held {
    }
    // The markers the style names after the edit (those of the cells that changed, and those the weight wrote again) are the save's to put in `office:styles`.
    if grow && !has_grow {
        ops.push(Op { prop: GRAPHIC, ns: Ns::Draw, local: "auto-grow-height", val: Val::Text("false".to_owned()) });
    } else if edit.is_empty() && dia.is_none() && !more {
        return Ok(None);
    }
    let mut wrote: Vec<(Ns, &'static str)> = Vec::new();
    match held {
        // The shape alone names the style: it is edited where it stands.
        Some(i) if live <= 1 => {
            // What was decoded of the style stays in the book: a decode reads the attributes **the file has** (`owned_dia` reads the part as it was, and the splice
            // holds every edit apart from it), so the style as it will be is never what a second decode would see, and an entry for it is what a fresh decode
        }
        // Others name it too: the shape gets a copy, put after the original.
        Some(i) => {
            let name = book.names.next(Fam::Graphic);
            if let Some(slot) = book.live.get_mut(i) {
                *slot -= 1;
            }
        }
        // A common style, or none: a new automatic style that names it as its parent, put at the end of `office:automatic-styles`.
        None => {
            // The parent is the common style the shape names, or the one its links name now.
            let parent_name = match &parent {
                Some(now) => now.as_deref(),
                None => current.as_deref(),
            };
        && held.is_none()
        && book.is_automatic(name)
    {
        return Err(WriteError::Unsupported("a shape whose style names an automatic style that is not one of the graphic family"));
    }
            match def.props.first().copied().flatten() {
                Some(props) => {
