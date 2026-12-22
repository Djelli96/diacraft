            let read_for = (self.session.revision(), k);
            if dialog.fitted.is_none_or(|(known, _)| known != read_for) {
                let size = self
                    .session
                    .document()
                    .and_then(|doc| diacraft_engine::draw::plan_fit(doc, dialog.page, Some(k)).ok().flatten())
                    .map(|plan| (plan.width, plan.height));
                dialog.fitted = Some((read_for, size));
            }
        }
            self.apply_page_setup(false);
        }
        // The Spacing dialog is drawn last, so that it is the one on top.
        self.routing_spacing_dialog(ctx, t);
    ui.label(RichText::new("Page Setup").font(theme::font(size::TAB + 1.0)).color(t.text));
    ui.add_space(6.0);
    // **The content is as tall for every tab**, and so is each list in it: a dialog that changes its size as its parts find theirs takes
    // several frames to settle in the middle of the window (and a scroll area left to shrink stays as small as it first saw its rows).
    let list_h = (content_h * 0.5).clamp(70.0, 190.0);
    let content = egui::ScrollArea::vertical()
        .id_salt("page_setup_content")
        .min_scrolled_height(content_h)
        .max_height(content_h)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(width - 14.0);
            match dialog.tab {
                // The three tabs with the Preview: it sits at the right of their controls, or under them in a narrow dialog.
            }
        });
    seen.push(("pagesetup.content".to_owned(), content.inner_rect, true));
    ui.add_space(6.0);
    if let Some(error) = &dialog.error {
        ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
        ui.add_space(4.0);
    }
            let words = RichText::new(label).font(theme::font(size::LABEL));
            let button = ui.add_enabled(enabled, egui::Button::new(words).min_size(egui::vec2(84.0, 26.0)));
            seen.push((key.to_owned(), button.rect, enabled));
            if button.clicked() {
                match key {
    if !list_open && !spacing_open {
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
