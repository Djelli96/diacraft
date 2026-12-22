use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
        self.ui.shape_data.define = Some(d);
        if pressed.cancel {
            self.close_define_shape_data();
        } else if pressed.ok {
            self.apply_define_shape_data();
        }
    ui.label(RichText::new(title).font(theme::font(size::TAB + 1.0)).color(t.text));
    ui.add_space(8.0);
    }
    // The list takes what the buttons under it, and developer mode's header, leave. It is that tall from the first frame, whatever room the card's
    // last place left it: a list that grew with the card took more frames to settle the fewer buttons stood under it.
    let list_h = boxes_h - if developer { 80.0 } else { 30.0 };
            ui.set_width(list_w - 8.0);
            ui.spacing_mut().item_spacing.y = 2.0;
            for (at, draft) in d.drafts.iter().enumerate() {
                let key = format!("data.field.{at}");
                let chosen = at == d.selected;
                let hit = if developer {
    // Rows of two buttons, as wide as half the list. Move Up and Move Down are developer mode's.
    let each = ((list_w - 8.0) / 2.0).max(60.0);
    let rows = [[("New", "data.new", 0), ("Delete", "data.delete", 1)], [("Move Up", "data.up", 2), ("Move Down", "data.down", 3)]];
    for row in rows.iter().take(if developer { 2 } else { 1 }) {
        ui.horizontal(|ui| {
            for &(label, key, press) in row {
                let enabled = match press {
                    0 => d.drafts.len() < MAX_FIELDS,
                seen.push((key.to_owned(), b.rect, enabled));
                if b.clicked() {
                    match press {
                        0 => pressed.new = true,
                        1 => pressed.delete = true,
                        2 => pressed.up = true,
                        _ => pressed.down = true,
                    }
                }
            }
        });
    }
    let boxes = Boxes { offered: Arc::clone(&d.offered), languages: Arc::clone(&d.languages), developer };
    let selected = d.selected;
        Defines::Shape(_) => "This shape has no shape data. New adds a field.",
        Defines::Set(_) => "This set has no fields. New adds a field.",
    };
    egui::ScrollArea::vertical().id_salt("define_data_boxes").max_height(boxes_h).auto_shrink([false, true]).show(ui, |ui| {
        ui.set_width(ui.available_width());
        match d.drafts.get_mut(selected) {
            None => {
                ui.label(RichText::new(none).font(theme::font(size::LABEL)).color(t.text_dim));
            }
        }
    });
    if let Some(error) = &d.error {
        ui.add_space(4.0);
        let said = ui.add(egui::Label::new(RichText::new(error.as_str()).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
        seen.push(("data.error".to_owned(), said.rect, true));
    }
        for (label, key, ok) in [("OK", "data.ok", true), ("Cancel", "data.cancel", false)] {
            let b = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
            seen.push((key.to_owned(), b.rect, true));
            if b.clicked() {
                if ok { pressed.ok = true } else { pressed.cancel = true }
            }
        }
    });
    if !list_open && ctx.memory(|m| m.focused().is_none()) && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
        pressed.ok = true;
    }
    if !list_open && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
        pressed.cancel = true;
    }
    // The engine holds at most 512 fields: so does the draft.
    if pressed.new && d.drafts.len() < MAX_FIELDS {
        let mut taken: HashSet<String> = d.drafts.iter().filter_map(|f| f.row.as_deref()).map(str::to_lowercase).collect();
        for made in d.drafts.iter().filter(|f| f.row.is_none()) {
            given_name(made, &mut taken);
        }
        let mut draft = Draft::made(&d.drawing_language);
        draft.label = given_name(&draft, &mut taken);
        d.drafts.push(draft);
        d.selected = d.drafts.len() - 1;
        d.error = None;
    }
    if pressed.delete && d.selected < d.drafts.len() {
        d.drafts.remove(d.selected);
        d.selected = d.selected.min(d.drafts.len().saturating_sub(1));
        d.error = None;
    }
    if (pressed.up && d.selected > 0) || (pressed.down && d.selected + 1 < d.drafts.len()) {
        let to = if pressed.up { d.selected - 1 } else { d.selected + 1 };
        d.drafts.swap(d.selected, to);
        d.selected = to;
        // Every field's sort key is its place: the keys are text, so they are padded to four digits (the dialog's own rule).
        for (n, draft) in d.drafts.iter_mut().enumerate() {
            draft.sort_key = format!("{:04}", n + 1);
        }
        d.error = None;
    }
    egui::ScrollArea::vertical().id_salt("ask_data_rows").max_height(280.0).auto_shrink([false, true]).show(ui, |ui| {
        ui.set_width(ui.available_width());
        for row in d.rows.iter_mut() {
            let key = format!("ask.{}", row.row);
            let choices: Vec<String> = match row.kind.as_str() {
                "boolean" => vec!["TRUE".to_owned(), "FALSE".to_owned()],
                "fixed_list" | "variable_list" => row.items.clone(),
                _ => Vec::new(),
            };
            if choices.is_empty() {
                let out = TextEdit::singleline(&mut row.value)
                    .font(theme::font(size::LABEL))
                    .text_color(t.text)
                    .desired_width(ui.available_width())
                    .char_limit(4_096)
                    .show(ui);
                out.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, &row.label));
                let rect = out.response.rect;
                if !row.prompt.is_empty() {
                    let response: &egui::Response = &out.response;
                    response.clone().screen_tip(&row.prompt);
                }
                seen.push((key, rect, true));
            } else {
                let combo = egui::ComboBox::from_id_salt(("ask_data_combo", &row.row))
                    .selected_text(RichText::new(if row.value.is_empty() { " " } else { row.value.as_str() }).font(theme::font(size::LABEL)))
                    .width(ui.available_width() - 8.0);
                let shown = combo.show_ui(ui, |ui| {
                    for (at, choice) in choices.iter().enumerate() {
                        let resp = ui.selectable_label(*choice == row.value, choice);
                        seen.push((format!("{key}.item.{at}"), resp.rect, true));
                        if resp.clicked() {
                            row.value.clone_from(choice);
                        }
                    }
                });
                shown.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, &row.label));
                seen.push((key, shown.response.rect, true));
            }
            ui.add_space(4.0);
        }
    });
    if let Some(error) = &d.error {
        ui.add_space(4.0);
        let said = ui.add(egui::Label::new(RichText::new(error.as_str()).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
        seen.push(("ask.error".to_owned(), said.rect, true));
    }
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        for (label, key, is_ok) in [("OK", "ask.ok", true), ("Cancel", "ask.cancel", false)] {
            let b = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
            seen.push((key.to_owned(), b.rect, true));
            if b.clicked() {
