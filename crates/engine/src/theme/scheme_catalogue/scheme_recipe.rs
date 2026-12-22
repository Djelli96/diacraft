impl SchemeRecipe {
    /// The lists of the two halves as the theme functions read them. A scheme has no background, no colour variant and no
    /// style variant.
    fn entries(&self) -> ThemeEntries {
        let [w1, w2, w3, w4, w5] = self.widths;
        let edged = |width: i64, dash: &str| line(width, self.cap, dash, FillEntry::Solid(self.edge.colour()));
        let lines = vec![
            edged(w1, "solid"),
            edged(w2, "solid"),
            edged(w3, "solid"),
            edged(w4, "dash"),
            edged(w5, "solid"),
            line(w1, self.cap, "solid", FillEntry::NoFill),
        ];
        let [first, medium, strong, tight] = self.effects.map(|e| e.entry(self.surface));
        let effects = vec![first, EffectEntry::default(), medium, strong, tight, EffectEntry::default()];
        let c = &self.connector;
        let (shape_fonts, connector_fonts) = fonts();
        let line_ex: Vec<Option<LineEx>> = line_extensions(self.rounding, 2, 6, Some(4), Some(6));
        ThemeEntries {
            background: None,
            colour_variants: Vec::new(),
            style_variants: Vec::new(),
            effect: StyleLists {
                fills: self.fills.iter().map(|p| Some(p.entry())).collect(),
                lines: lines.into_iter().map(Some).collect(),
                effects: effects.into_iter().map(Some).collect(),
            },
            connector: StyleLists {
                fills: vec![Some(FillEntry::Solid(PH.colour())); 3],
                lines: c.widths.iter().map(|&w| Some(line(w, c.cap, "solid", FillEntry::Solid(c.colour.colour())))).collect(),
                effects: c.effects.iter().map(|e| Some(e.entry(None))).collect(),
            },
            line_ex,
            connector_line_ex: line_extensions(c.rounding, c.arrow_size, 3, None, None),
            fill_props: vec![Some(FillProps { pattern: Some(1) }); 6],
            fonts: shape_fonts,
            connector_fonts,
        }
    }

    /// A theme part that holds the scheme's lists under its number. Its colours and typefaces are placeholders that no drawing gets.
        let mut colours = [Rgba::BLACK; 12];
        colours[1] = Rgba::WHITE;
        let def = ThemeDef {
            name: self.name.to_owned(),
            // The GUID of the catalogue's pattern (`catalogue.rs`), which no reader looks at.
            scheme: SchemeId {
                scheme_enum: self.number,
                scheme_guid: Some(Arc::from(format!("{{D1AC4AF7-0000-4000-8000-{:012X}}}", self.number).as_str())),
            },
            colours,
            major_font: "Liberation Sans".to_owned(),
            minor_font: "Liberation Sans".to_owned(),
            entries: self.entries(),
            effect_background_fills: background_gradient_fills(60_000, 90.0),
            connector_background_fills: connector_background_fills(),
        };
        theme_part_bytes(&def).ok().map(Arc::from)
    }
