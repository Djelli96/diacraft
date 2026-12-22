    ui.horizontal(|ui| {
        let has_selection = d.selected.is_some_and(|i| i < d.rows.len());
        for (label, key, enabled) in
            [("New...", "layers.new", true), ("Remove", "layers.remove", has_selection), ("Rename...", "layers.rename", has_selection)]
        {
            let b = ui.add_enabled(enabled, egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 24.0)));
            seen.push((key.to_owned(), b.rect, enabled));
            if !b.clicked() {
                continue;
            }
            match key {
                "layers.new" => d.new_layer = Some(NewLayer::default()),
                _ => {
                    if let Some(at) = d.selected {
                        match d.rows.get(at).map(Row::shapes) {
                            Some(0) | None => d.remove(at, false),
                            Some(_) => d.confirm = Some(at),
                        }
                    }
                }
            }
        }
    });
    let edit = edit.accessible_name("Layer name");
    seen.push((format!("layers.row.{at}.name_edit"), edit.rect, true));
    if let Some(at) = d.confirm {
        let (name, shapes) = d.rows.get(at).map(|r| (r.name.clone(), r.shapes())).unwrap_or_default();
        ui.add_space(4.0);
        ui.add(
            egui::Label::new(
                RichText::new(format!("Layer \"{name}\" has {shapes} shape(s) on it.")).font(theme::font(size::LABEL)).color(t.notice_text),
            )
            .wrap(),
        );
        ui.horizontal(|ui| {
            for (label, key) in [
                ("Delete the layer and its shapes", "layers.remove_with_shapes"),
                ("Delete the layer, keep the shapes", "layers.remove_keep"),
                ("Cancel", "layers.remove_cancel"),
            ] {
                let b = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))));
                seen.push((key.to_owned(), b.rect, true));
                if b.clicked() {
                    match key {
                        "layers.remove_with_shapes" => d.remove(at, true),
                        "layers.remove_keep" => d.remove(at, false),
                        _ => d.confirm = None,
                    }
                }
            }
        });
    }
    ui.add_space(6.0);
    let selected = d.selected.filter(|i| *i < d.rows.len());
    ui.horizontal(|ui| {
        ui.label(RichText::new("Layer color").font(theme::font(size::LABEL)).color(if selected.is_some() { t.text } else { t.text_dim }));
        let current = selected.and_then(|i| d.rows.get(i)).and_then(|r| r.colour);
        let (rect, resp) = ui.allocate_exact_size(vec2(36.0, 20.0), Sense::click());
        let none = ui.painter_at(rect);
        none.rect(
            rect,
            CornerRadius::same(3),
            t.input_fill,
            Stroke::new(1.0, if current.is_none() { t.accent } else { t.input_border }),
            StrokeKind::Inside,
        );
        none.text(rect.center(), egui::Align2::CENTER_CENTER, "None", theme::font(size::LABEL - 2.0), t.text_dim);
        seen.push(("layers.colour.none".to_owned(), rect, selected.is_some()));
        if resp.clicked()
            && let Some(row) = selected.and_then(|i| d.rows.get_mut(i))
        {
            row.colour = None;
        }
        for (k, c) in table.iter().enumerate() {
            let (rect, resp) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::click());
            let p = ui.painter_at(rect);
            let chosen = current == Some(*c);
            p.rect(
                rect.shrink(1.0),
                CornerRadius::same(2),
                swatch(*c),
                Stroke::new(if chosen { 2.0 } else { 1.0 }, if chosen { t.accent } else { t.input_border }),
                StrokeKind::Inside,
            );
            seen.push((format!("layers.colour.{k}"), rect, selected.is_some()));
            if resp.clicked()
                && let Some(row) = selected.and_then(|i| d.rows.get_mut(i))
            {
                row.colour = Some(*c);
                d.swatch = Some(*c);
            }
        }
    });
    ui.horizontal(|ui| {
        ui.label(RichText::new("Transparency").font(theme::font(size::LABEL)).color(if selected.is_some() { t.text } else { t.text_dim }));
        let mut percent = selected.and_then(|i| d.rows.get(i)).map_or(0.0, |r| r.transparency * 100.0);
        let enabled = selected.is_some();
        slider.widget_info(|| egui::WidgetInfo::slider(enabled, percent, "Layer transparency".to_owned()));
        let slider = slider.accessible_name("Layer transparency");
        seen.push(("layers.transparency".to_owned(), slider.rect, enabled));
        let mut changed = slider.changed();
        let typed = ui.add_enabled(enabled, egui::DragValue::new(&mut percent).range(0.0..=100.0).suffix("%").fixed_decimals(0));
        let typed = typed.accessible_name("Layer transparency in percent");
        seen.push(("layers.transparency_box".to_owned(), typed.rect, enabled));
        changed |= typed.changed();
        if changed && let Some(row) = selected.and_then(|i| d.rows.get_mut(i)) {
            row.transparency = (percent / 100.0).clamp(0.0, 1.0);
        }
    });
    let r = ui.checkbox(&mut d.unreferenced, RichText::new("Remove unreferenced layers").font(theme::font(size::LABEL)).color(t.text));
    seen.push(("layers.unreferenced".to_owned(), r.rect, true));
}
