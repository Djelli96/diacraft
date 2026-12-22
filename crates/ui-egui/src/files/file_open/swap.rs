        let apply_theme = self.session.apply_theme_to_new_shapes();
        let editing: Vec<String> = self.session.editing_languages().iter().map(|tag| tag.as_str().to_owned()).collect();
        if let Some(store) = &self.my_shapes {
            self.session.set_my_shapes_store(Arc::clone(store));
        }
        self.session.set_apply_theme_to_new_shapes(apply_theme);
        self.session.set_editing_languages(&editing);
        self.give_proofing_settings();
        self.offer_fetched_dictionaries();
        self.stencils_after_open();
