        Looks(styles.iter().map(|style| Look::of(style, notes)).collect())
    }

    /// The look of what has the styles at `places`, a later one over an earlier.
        places.iter().filter_map(|place| self.0.get(*place)).fold(Look::default(), |look, later| look.under(*later))
    }
}

