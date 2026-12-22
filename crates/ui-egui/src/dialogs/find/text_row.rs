}

/// A caption, a box with a button for the earlier entries: Enter in the box is Find Next, and Escape closes the dialog.
    ui.horizontal(|ui| {
        ui.add_sized(vec2(80.0, 20.0), egui::Label::new(RichText::new(caption).font(theme::font(size::LABEL)).color(t.text)));
        let edit = ui.add(egui::TextEdit::singleline(text).desired_width(200.0).char_limit(FIELD_CHARS).font(theme::font(size::LABEL)));
        edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, name));
        seen.push((name.to_owned(), edit.rect, true));
        if focus {
            edit.request_focus();
        }
        if edit.lost_focus() {
            let (enter, escape) = ui.input(|i| (i.key_pressed(Key::Enter), i.key_pressed(Key::Escape)));
            if escape {
                *close = true;
            } else if enter && name == "find.what" {
                *action = Some(Action::Next);
                edit.request_focus();
            }
        }
        let (rect, button) = ui.allocate_exact_size(vec2(22.0, 22.0), egui::Sense::click());
        if button.hovered() {
            ui.painter().rect_filled(rect, 3.0, t.hover);
        }
        button.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Earlier entries"));
        seen.push((format!("{name}.earlier"), rect, true));
        egui::Popup::menu(&button).close_behavior(egui::PopupCloseBehavior::CloseOnClick).show(|ui| {
            if history.is_empty() {
                ui.label(RichText::new("Nothing earlier").font(theme::font(size::LABEL)).color(t.text_dim));
            }
            for (i, entry) in history.iter().enumerate() {
                let item = ui.button(RichText::new(shown(entry, 40)).font(theme::font(size::LABEL)));
                seen.push((format!("{name}.history.{i}"), item.rect, true));
                if item.clicked() {
                    text.clone_from(entry);
                }
            }
        });
    });
