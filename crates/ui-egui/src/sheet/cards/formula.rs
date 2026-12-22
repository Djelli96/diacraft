    let (mut ok, mut cancel) = (false, false);
    ctx.input_mut(|i| {
        ok = i.consume_key(Modifiers::COMMAND, Key::Enter);
        cancel = i.consume_key(Modifiers::NONE, Key::Escape);
    });
    let id = edit_id();
    if edit.fresh {
        let mut state = egui::text_edit::TextEditState::load(ctx, id).unwrap_or_default();
        let end = edit.text.chars().count();
        state.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(end))));
        state.store(ctx, id);
        edit.fresh = false;
        ctx.memory_mut(|m| m.request_focus(id));
    } else if ctx.memory(|m| m.focused().is_none()) {
        // The card is modal: the text box has the keyboard unless a button of the card has it (Tab moves there).
        ctx.memory_mut(|m| m.request_focus(id));
    }
    let fault = edit.fault.as_ref().map(|f| (f.start, f.end));
    let (ink, error) = (t.text, t.sheet_error);
    let layout_font = font.clone();
    egui::ScrollArea::vertical().id_salt("sheet_formula_text").max_height(text_h).auto_shrink([false, true]).show(ui, |ui| {
        let out = TextEdit::multiline(&mut edit.text)
            .id(id)
            .font(font.clone())
            .text_color(ink)
            .desired_width(width - 8.0)
            .desired_rows(rows)
            .char_limit(MAX_EDIT_CHARS)
            .layouter(&mut layouter)
            .show(ui);
        out.response.response.widget_info(|| WidgetInfo::labeled(Role::MultilineTextInput, true, "Formula"));
        seen.push(("sheet.card.formula.text".to_owned(), out.response.response.rect.intersect(ui.clip_rect()), true));
        if out.response.response.changed() {
            edit.text_changed();
        }
    });
    let problem = edit.refusal.as_ref().map(|r| edit.fault.as_ref().map_or_else(|| r.clone(), |f| f.words.clone()));
    if let Some(words) = problem {
        let label = ui.add(egui::Label::new(RichText::new(words).font(theme::font(size::LABEL)).color(t.sheet_error)).wrap());
        seen.push(("sheet.card.formula.words".to_owned(), label.rect, false));
        seen.push(("sheet.card.formula.value".to_owned(), label.rect, false));
    }
        let button = ui.add(egui::Button::new(RichText::new("OK").font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
        seen.push(("sheet.card.formula.ok".to_owned(), button.rect, true));
        let button = ui.add(egui::Button::new(RichText::new("Cancel").font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
        seen.push(("sheet.card.formula.cancel".to_owned(), button.rect, true));
