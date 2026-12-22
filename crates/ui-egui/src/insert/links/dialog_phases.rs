        if pressed.new {
            dialog.rows.push(Row::made());
            dialog.selected = dialog.rows.len() - 1;
            dialog.error = None;
        }
        if pressed.delete && dialog.selected < dialog.rows.len() {
            dialog.rows.remove(dialog.selected);
            dialog.selected = dialog.selected.min(dialog.rows.len().saturating_sub(1));
            dialog.error = None;
        }
        // Default marks the row chosen and clears the others: one link is the default.
        if pressed.default {
            let chosen = dialog.selected;
            for (at, row) in dialog.rows.iter_mut().enumerate() {
                row.default = at == chosen && !row.default;
            }
        }
        if pressed.browse_place
            && let Some(row) = dialog.rows.get(dialog.selected)
        {
            dialog.target = Some(TargetPicker::open(row, &dialog.pages));
        }
        if pressed.local_file && local_file_live {
            dialog.awaiting_file = Some(dialog.selected);
            self.ui.insert.want_link_file = true;
        }
        self.ui.insert.links = Some(dialog);
        if pressed.cancel {
            self.close_links();
        } else if pressed.ok {
            self.apply_links();
        }
    // What the list is for: the one shape's links, or the links to add to several, which keep their own.
    let words = if dialog.adding() {
        format!("Hyperlinks to add to the {} shapes selected (the links they have are kept)", dialog.ids.len())
    } else {
        "Hyperlinks of this shape".to_owned()
    };
    let head = ui.label(RichText::new(words).font(theme::font(size::LABEL)).color(t.text_dim));
    seen.push(("links.heading".to_owned(), head.rect, true));
    ui.add_space(2.0);
    egui::ScrollArea::vertical().id_salt("hyperlinks_list").max_height(112.0).auto_shrink([false, true]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        for (at, row) in dialog.rows.iter().enumerate() {
                dialog.selected = at;
            }
        }
    });
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        for (label, key, set) in [("New", "links.new", 0), ("Delete", "links.delete", 1), ("Default", "links.default", 2)] {
            let b = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(72.0, 24.0)));
            seen.push((key.to_owned(), b.rect, true));
            if b.clicked() {
                match set {
                    0 => pressed.new = true,
                    1 => pressed.delete = true,
                    _ => pressed.default = true,
                }
            }
        }
    });
    let selected = dialog.selected;
    if let Some(row) = dialog.rows.get_mut(selected) {
    if let Some(error) = &dialog.error {
        ui.add_space(4.0);
        ui.label(RichText::new(error.as_str()).font(theme::font(size::LABEL)).color(t.notice_text));
    }
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        for (label, key, ok) in [("OK", "links.ok", true), ("Cancel", "links.cancel", false)] {
            let enabled = !ok || !waiting;
            seen.push((key.to_owned(), b.rect, enabled));
            if b.clicked() {
                if ok { pressed.ok = true } else { pressed.cancel = true }
            }
        }
    });
    // The Hyperlink picker over the dialog has the keys, and so has an open menu. Asked before anything is drawn: Escape closes the menu and is not the dialog's.
    let own_keys = dialog.target.is_none() && !egui::Popup::is_any_open(ctx);
    // The rows wait for the file the picker was asked for, so that it goes to the row it was asked for.
    let waiting = dialog.awaiting_file.is_some();
    if own_keys && !waiting && ctx.memory(|m| m.focused().is_none()) && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
        pressed.ok = true;
    }
    if own_keys && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
        pressed.cancel = true;
    }
