/// The shapes of the drawing, as `(page, shape)`, made when a link or a conflict first asks.
#[derive(Default)]
        self.0
            .get_or_insert_with(|| {
                let mut out = HashSet::new();
                for page in doc.pages.iter() {
