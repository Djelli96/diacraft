}

impl<'a> Iterator for Pieces<'a> {
    type Item = Piece<'a>;

    fn next(&mut self) -> Option<Piece<'a>> {
        let rest = self.rest?;
        let offset = self.offset;
        let (text, after) = match rest.split_once(';') {
            Some((text, after)) => (text, Some(after)),
            None => (rest, None),
        };
        self.rest = after;
        // The piece and its `;`: the next piece starts one byte after the text, and past the end of the string there is none.
        self.offset = offset.saturating_add(text.len()).saturating_add(1);
        Some(Piece { text, offset })
    }
