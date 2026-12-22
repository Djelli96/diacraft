/// The notes of an element, joined by a line end.
pub(crate) struct Documentation {
        Documentation { gathered: Gathered::new(), is_first: true }
    }

        if !self.is_first {
            self.gathered.push("\n");
        }
        self.is_first = false;
        self.gathered.push_text_of(el);
    }
}

