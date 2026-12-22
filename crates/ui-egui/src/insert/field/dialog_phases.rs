        // The item's dialog may have gone without this one (another drawing replaced the one it was about).
        if self.ui.data_graphic_item.is_none() {
            self.close_item_field();
        }
        if self.ui.insert.field.as_ref().is_some_and(|d| d.stale) {
            self.refresh_field_sample();
        }
        if changed {
            // Only a field of a shape's text has a sample to ask for again.
            dialog.error = None;
        }
        self.ui.insert.field = Some(dialog);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        let column = (width - 12.0) / 2.0;
        ui.vertical(|ui| {
            ui.set_width(column);
                ui.spacing_mut().item_spacing.y = 2.0;
                for at in 0..dialog.categories.len() {
                    let (label, key) = (dialog.categories[at].label.clone(), format!("field.category.{}", dialog.categories[at].id));
                    let chosen = dialog.cat == Some(at);
                        dialog.cat = Some(at);
                        dialog.field = 0;
                        dialog.format = 0;
                        changed = true;
                    }
                }
            let listed = dialog.category().map(|c| c.fields.clone()).unwrap_or_default();
            egui::ScrollArea::vertical().id_salt("field_names").max_height(ROW_H * 8.0 + 8.0).auto_shrink([false, true]).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                if dialog.is_custom() {
                    ui.label(RichText::new("Type a ShapeSheet formula below.").font(theme::font(size::LABEL)).color(t.text_disabled));
                } else if listed.is_empty()
                    && let Some(category) = dialog.category().filter(|c| !c.none.is_empty())
                {
                    ui.label(RichText::new(category.none).font(theme::font(size::LABEL)).color(t.text_disabled));
                }
                for (at, f) in listed.iter().enumerate() {
    ui.add_space(8.0);
    // Insert > Field shows the box with Custom Formula; More Fields... always does, greyed for the other categories.
    let custom = dialog.is_custom();
        let out = ui
            .add_enabled_ui(custom, |ui| {
                TextEdit::singleline(&mut dialog.formula)
                    .font(theme::font(size::LABEL))
                    .text_color(if custom { t.text } else { t.text_disabled })
                    .desired_width(ui.available_width())
                    .char_limit(if for_item { MAX_FIELD_CHARS } else { 4_096 })
                    .show(ui)
            })
            .inner;
        out.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, custom, "Custom formula"));
        seen.push(("field.formula".to_owned(), out.response.rect, custom));
        ui.horizontal(|ui| {
            ui.label(RichText::new("Data Format").font(theme::font(size::LABEL)).color(t.text_dim));
            let formats = dialog.formats().to_vec();
            let out = combo.show_ui(ui, |ui| {
                if ui.selectable_label(dialog.format == 0, "Default").clicked() {
                    dialog.format = 0;
                    changed = true;
                }
                for (at, f) in formats.iter().enumerate() {
                    if ui.selectable_label(dialog.format == at + 1, &f.label).clicked() {
                        dialog.format = at + 1;
                        changed = true;
                    }
                }
            });
            out.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, "Data Format"));
            seen.push(("field.format".to_owned(), out.response.rect, true));
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Sample data format").font(theme::font(size::LABEL)).color(t.text_dim));
            match &dialog.sample {
                Ok(text) if text.is_empty() => ui.label(RichText::new("(nothing)").font(theme::font(size::LABEL)).color(t.text_disabled)),
                Ok(text) => ui.label(RichText::new(text.as_str()).font(theme::font(size::LABEL)).color(t.text)),
                Err(why) => ui.label(RichText::new(why.as_str()).font(theme::font(size::LABEL)).color(t.notice_text)),
            };
        });
    }
    if let Some(error) = &dialog.error {
        ui.add_space(4.0);
        ui.label(RichText::new(error.as_str()).font(theme::font(size::LABEL)).color(t.notice_text));
    }
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        // The two uses of the dialog have help of their own.
        }
        for (label, key, is_ok) in [("OK", "field.ok", true), ("Cancel", "field.cancel", false)] {
            let enabled = !is_ok || dialog.can_ok();
            seen.push((key.to_owned(), b.rect, enabled));
            if b.clicked() {
