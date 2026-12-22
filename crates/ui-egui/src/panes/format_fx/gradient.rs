        let name = base(target);
        let target_word = target.word();
        let shown = KINDS.iter().find(|(word, _)| *word == kind.word()).map(|(_, text)| (*text).to_owned());
        let items: Vec<(String, Value)> =
            KINDS.iter().map(|(word, text)| ((*text).to_owned(), json!({"target": target_word, "kind": word}))).collect();
        match kind {
            GradientKind::Linear => {
                let shown = direction_of(held.angle).unwrap_or("Custom").to_owned();
                let items: Vec<(String, Value)> =
                    DIRECTIONS.iter().map(|(text, degrees)| ((*text).to_owned(), json!({"target": target_word, "angle": degrees}))).collect();
                let shapes = self.format_target();
                let at = shapes.as_ref().map(|(page, ids)| Target { page: *page, ids });
                let angle = Some(format!("{}\u{b0}", number_text(held.angle)));
                self.pane_field(ui, t, Field { label: "Angle", name: &format!("{name}.angle"), shown: angle, enabled, why_not: None, target: at });
            }
            GradientKind::Radial | GradientKind::Rectangular => {
                let origins: Vec<(&str, &str)> =
                    RADIAL_ORIGINS.iter().filter(|(word, _)| kind == GradientKind::Radial || !matches!(*word, "top" | "bottom")).copied().collect();
                let at = GradientKind::origin_of(held.dir);
                let shown = origins.iter().find(|(word, _)| *word == at).map(|(_, text)| (*text).to_owned());
                let items: Vec<(String, Value)> = origins
                    .iter()
                    .map(|(word, text)| ((*text).to_owned(), json!({"target": target_word, "kind": kind.word(), "origin": word})))
                    .collect();
        let (add_on, remove_on) = (enabled && held.stops.len() < diacraft_engine::formatting::MAX_GRADIENT_STOPS, enabled && held.stops.len() > 2);
        ui.horizontal(|ui| {
            ui.add_space(LABEL_W + ui.spacing().item_spacing.x);
            for (label, tag, on, params) in [
                ("Add stop", "add", add_on, json!({"target": target_word, "add_stop": true})),
                ("Remove stop", "remove", remove_on, json!({"target": target_word, "remove_stop": true})),
            ] {
                let r = ui.add_enabled(on, egui::Button::new(egui::RichText::new(label).font(theme::font(size::LABEL))));
                r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, on, label));
                self.note(format!("{name}.{tag}"), r.rect, on);
                if r.clicked() && on {
                    self.pane_send("format.gradient", params);
                }
            }
        });
        self.stop_colour(ui, t, target, enabled);
        let shapes = self.format_target();
        let at = shapes.as_ref().map(|(page, ids)| Target { page: *page, ids });
        let position = Some(format!("{}%", number_text(stop.position * 100.0)));
        let position_name = format!("{name}.stop.position");
        self.pane_field(ui, t, Field { label: "Position", name: &position_name, shown: position, enabled, why_not: None, target: at });
        let place = stop.position * 100.0;
        let (down, up) = room(place);
        if let Some(step) = self.step_buttons(ui, &position_name, (enabled && down, enabled && up), ("Move the stop back", "Move the stop forward")) {
            self.pane_send("format.gradient", json!({"target": target_word, "stop_position": stepped(place, step) / 100.0}));
        }
        let at = shapes.as_ref().map(|(page, ids)| Target { page: *page, ids });
        let trans = Some(format!("{}%", number_text(stop.transparency)));
        let trans_name = format!("{name}.stop.transparency");
        self.pane_field(ui, t, Field { label: "Transparency", name: &trans_name, shown: trans, enabled, why_not: None, target: at });
        let (down, up) = room(stop.transparency);
        if let Some(step) = self.step_buttons(ui, &trans_name, (enabled && down, enabled && up), ("Less transparent", "More transparent")) {
            self.pane_send("format.gradient", json!({"target": target_word, "stop_transparency": stepped(stop.transparency, step)}));
        }
        let mut value = stop.transparency;
        let extra = json!({"target": target_word, "stop": selected}).to_string();
        if target == GradientTarget::Fill {
            let on = held.rotate_with_shape;
            let r = ui.add_enabled(
                enabled,
                egui::Checkbox::new(
                    &mut { on },
                    egui::RichText::new("Rotate with shape").font(theme::font(size::LABEL)).color(label_colour(t, enabled)),
                ),
            );
            widgets::name_check(&r, enabled, on, "Rotate with shape");
            self.note(format!("{name}.rotate"), r.rect, enabled);
            if r.clicked() && enabled {
                self.pane_send("format.gradient", json!({"rotate_with_shape": !on}));
            }
        }
