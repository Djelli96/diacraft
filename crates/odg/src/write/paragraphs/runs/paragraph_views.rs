        // The letters of the run in force, by script type: a run's language is written into the triplet of the type most of them belong to. A field's shown text is no part of
        // them, as the reader counts the text a run holds itself.
            match runs.last_mut() {
                Some(last) if key_of(&last.props) == key_of(&props) && last.end == start => last.end = end,
                _ => runs.push(Run { start, end, props }),
            }
        }
        if runs.iter().any(|r| r.props.is_some()) {
            view.runs = runs;
        }
        // A field that lies wholly in one paragraph is listed with it: where its characters are.
        if let TextPart::Fld { text: shown, .. } = part
            && !shown.is_empty()
            && !shown.contains('\n')
        {
        }
        match part {
            TextPart::Chars(chars) | TextPart::Fld { text: chars, .. } => {
                let own_letters = matches!(part, TextPart::Chars(_));
                for (i, piece) in chars.split('\n').enumerate() {
                    if i > 0 {
    let bytes: usize = text
        .parts
        .iter()
        .map(|p| if let TextPart::Chars(c) | TextPart::Fld { text: c, .. } = p { c.len() } else { 0 })
        .fold(0usize, usize::saturating_add);
        return Err("a text of more than 16 MiB (a retext of it is not written)");
    }
    for part in &text.parts {
        *steps = steps.saturating_add(1);
        match part {
            // A field's shown text is among the paragraph's characters, and its element stays where the file has it, as any field's.
            TextPart::Chars(c) | TextPart::Fld { text: c, .. } => {
            }
            // A node the reader kept whole (a bookmark) is zero-width and no part of the paragraph's characters.
            TextPart::Cp(_) | TextPart::Pp(_) | TextPart::OdfRaw(_) => {}
            _ => return Err(WORDS_FIELD),
        }
    }
