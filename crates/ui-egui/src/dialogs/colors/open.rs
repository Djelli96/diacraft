        let current = match crate::ribbon::pickers::colour_of(self, key) {
            Mix::One(rgb) => rgb,
            _ => None,
        };
        // A text box that is open: what the colour is for is the characters selected in it (what `format.text` does with the box the same way).
        let text = if key == "color" { self.open_text_selection().map(|open| (open.page, open.id, open.range)) } else { None };
        if text.is_some() {
            self.commit_pending_text();
        }
