                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 2.0;
                    let Some(row) = d.rows.get(at).cloned() else { continue };
                    let name = format!("assign.layer.{at}");
                    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::click());
                    let enabled = !row.locked;
                    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, enabled, row.now == Tri::On, &row.name));
                    let painter = ui.painter_at(rect);
                    if resp.hovered() && enabled {
                        painter.rect_filled(rect, CornerRadius::same(3), t.hover);
                    }
                    paint_tick(
                        &painter,
                        egui::Rect::from_center_size(egui::pos2(rect.left() + 11.0, rect.center().y), vec2(14.0, 14.0)),
                        tri_of(row.now),
                        enabled,
                    );
                    let label = if row.locked { format!("{} (locked)", row.name) } else { row.name.clone() };
                    painter.text(
                        egui::pos2(rect.left() + 26.0, rect.center().y),
                        egui::Align2::LEFT_CENTER,
                        label,
                        theme::font(size::LABEL),
                        if enabled { t.text } else { t.text_dim },
                    );
                    seen.push((name, rect, enabled));
                    if resp.clicked() && enabled {
                        d.cycle(at);
                    }
                }
    ui.add_space(6.0);
    let listed = !d.rows.is_empty();
    ui.horizontal(|ui| {
        for (label, key) in [("All", "assign.all"), ("None", "assign.none"), ("New...", "assign.new")] {
            // All and None have nothing to tick while the list is empty.
            let enabled = listed || key == "assign.new";
            seen.push((key.to_owned(), b.rect, enabled));
            if b.clicked() {
                match key {
                    "assign.all" => d.rows.iter_mut().filter(|r| !r.locked).for_each(|r| r.now = Tri::On),
                    "assign.none" => d.rows.iter_mut().filter(|r| !r.locked || r.start != Tri::Off).for_each(|r| r.now = Tri::Off),
                    _ => d.new_layer = Some(NewLayer::default()),
                }
            }
        }
    });
    ui.add_space(4.0);
    let r = ui.checkbox(&mut d.preserve, RichText::new("Preserve group member layers").font(theme::font(size::LABEL)).color(t.text));
    seen.push(("assign.preserve".to_owned(), r.rect, true));
    if let Some(error) = &d.error {
        ui.add_space(4.0);
        let said = ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
        seen.push(("assign.error".to_owned(), said.rect, true));
    }
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        for (label, key) in [("OK", "assign.ok"), ("Cancel", "assign.cancel")] {
            let b = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
            seen.push((key.to_owned(), b.rect, true));
            if b.clicked() {
    // With New Layer over it the keys are New Layer's.
    let own_keys = d.new_layer.is_none() && !egui::Popup::is_any_open(ctx);
    if own_keys && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
