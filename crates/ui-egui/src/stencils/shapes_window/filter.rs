        let response = field.add(
            egui::TextEdit::singleline(&mut buffer)
                .hint_text("Search shapes"),
        );
        response.widget_info(|| WidgetInfo::labeled(Role::TextInput, true, "Search shapes"));
        self.pane_focusable(ui, &response, Part::Search);
        if response.has_focus() {
        let enter = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        if enter {
            && let Err(e) = self.execute("window.shapeFilter", &json!({"query": query}))
        {
            self.set_notice(&e.to_string());
        }
            // Stop search takes the results away, shows the title list and the stencil as they were, and the box is empty after it.
            match self.execute("shapes.search", &json!({"text": ""})) {
                Ok(_) => self.ui.stencils.filter.clear(),
                Err(e) => self.set_notice(&e.to_string()),
            }
        } else if (enter || pressed) && !self.ui.stencils.filter.trim().is_empty() {
            let words = self.ui.stencils.filter.clone();
            if let Err(e) = self.execute("shapes.search", &json!({"text": words})) {
                self.set_notice(&e.to_string());
            }
        }
