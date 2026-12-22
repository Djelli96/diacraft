        let rgb = match self.text_colour_mix() {
            Mix::One(c) => Some(c),
            _ => None,
        };
        let font = match self.font_mix() {
            Mix::One(f) => f,
            _ => None,
        };
        let size = match self.size_mix() {
            Mix::One(t) => Some(t as f64 / 1000.0),
            _ => None,
        };
        let one = |p: Press| self.press_state(p);
        let pressed_one = |list: &[(Press, &'static str)]| list.iter().find(|(p, _)| self.press_state(*p) == Pressed::On).map(|(_, w)| *w);
        let align = pressed_one(&[
            (Press::Left, "left"),
            (Press::Center, "center"),
            (Press::Right, "right"),
            (Press::Justify, "justify"),
            (Press::Distributed, "distributed"),
        ]);
        let valign = pressed_one(&[(Press::Top, "top"), (Press::Middle, "middle"), (Press::Bottom, "bottom")]);
        let case = match (self.press_state(Press::AllCaps), self.press_state(Press::SmallCaps)) {
            (Pressed::On, _) => Some("all_caps"),
            (_, Pressed::On) => Some("small_caps"),
            (Pressed::Off, Pressed::Off) => self.case_of_view(),
            _ => None,
        };
            font,
            size,
            colour: rgb,
            bold: one(Press::Bold),
            italic: one(Press::Italic),
            underline: one(Press::Underline),
            strike: one(Press::Strike),
            align,
            valign,
            case,
            position: None,
            language: None,
            transparency: None,
            scale: None,
            spacing: None,
            ind_left: None,
            ind_right: None,
            ind_first: None,
            space_before: None,
            space_after: None,
            line: None,
            margins: [None; 4],
            tabs_differ: false,
            tabs_first: Vec::new(),
            default_tab: None,
            bullet: None,
            bullet_chars: None,
            bullet_size: None,
            text_position: None,
        let mut unit = Unit::Inch;
        if let Some((page, ids, at)) = self.text_dialog_target() {
            if let Some(settings) = self.page_settings_now(page) {
                unit = paper_unit(settings.ruler_unit);
            }
            let doc = self
                .session
                .document()
