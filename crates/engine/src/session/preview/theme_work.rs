}

impl ThemeWork {
    /// The copy with the theme applied to it: the work that costs.
        theme::made_preview(&self.doc, &[self.page], self.choice, self.base).map_err(|e| e.into_engine(THEME_ID))
    }
}

