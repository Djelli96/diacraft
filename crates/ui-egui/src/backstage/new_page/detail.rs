
use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
    ui.scope_builder(UiBuilder::new().max_rect(area), |ui| {
        egui::ScrollArea::vertical().id_salt("new_detail_scroll").auto_shrink([false, false]).show(ui, |ui| {
            let width = ui.available_width().max(1.0);
            let wide = width >= 560.0;
            let side = if wide { 220.0_f32 } else { width.min(220.0) };
            let words_w = if wide { (width - side - 28.0).max(160.0) } else { width };
            let (picture, _) = ui.allocate_exact_size(vec2(side, side * 0.8), Sense::hover());
            ui.painter().rect(picture, CornerRadius::same(6), t.backstage_tile, Stroke::new(1.0, t.tile_border), StrokeKind::Inside);
            let words_at = if wide { pos2(picture.right() + 28.0, picture.top()) } else { pos2(picture.left(), picture.bottom() + 14.0) };
            let words = Rect::from_min_size(words_at, vec2(words_w, 400.0));
            let inner = ui.scope_builder(UiBuilder::new().max_rect(words), |ui| {
                ui.set_width(words_w);
                ui.add_space(2.0);
                if !card.category.is_empty() {
                    ui.add(egui::Label::new(egui::RichText::new(&card.category).font(theme::font(size::LABEL + 1.0)).color(t.text_dim)).wrap());
                    ui.add_space(8.0);
                }
                if !card.description.is_empty() {
                    ui.add(egui::Label::new(egui::RichText::new(&card.description).font(theme::font(size::LABEL + 1.0)).color(t.text)).wrap());
                    ui.add_space(8.0);
                }
                for start in &card.starts {
                    let label = match start.units {
                        Units::Metric => "Metric Units",
                        Units::Us => "US Units",
                    };
                    let response = ui.radio_value(&mut selected, start.units, label);
                }
                let (w, h) = card.starts.iter().find(|v| v.units == selected).map_or(card.page, |v| v.page);
                if w > 0.0 && h > 0.0 {
                    let (w, h, unit) = match selected {
                        Units::Us => (w, h, "in"),
                    };
                    let page = format!("Page {} × {} {unit}", number_words(w), number_words(h));
                    ui.add(egui::Label::new(egui::RichText::new(page).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
                }
            });
            let mut below = inner.response.rect.bottom().max(picture.bottom()) + 18.0;
            if !card.choices.is_empty() {
            }
            let buttons = Rect::from_min_size(pos2(picture.left(), below), vec2(width.min(260.0), 34.0));
            for (n, (label, key, primary)) in
                [("Create", "backstage.detail.create", true), ("Close", "backstage.detail.close", false)].into_iter().enumerate()
            {
                let r = Rect::from_min_size(buttons.min + vec2(n as f32 * 100.0, 0.0), vec2(92.0, 34.0));
                let usable = enabled || !primary;
                let text = egui::RichText::new(label).font(theme::font(size::LABEL + 1.0));
                let mut button = egui::Button::new(text);
                if primary {
                    button = button.fill(t.accent_soft).stroke(Stroke::new(1.5, t.accent));
                }
                let resp = ui.put(r, button.sense(if usable { Sense::click() } else { Sense::hover() }));
                widgets::name_button(&resp, usable, label);
                if resp.menu_tip(tip(label, usable)).clicked() && usable {
                    if primary { create = true } else { close = true }
                }
            }
            ui.allocate_rect(Rect::from_min_max(picture.min, pos2(picture.left() + width, buttons.bottom() + 8.0)), Sense::hover());
        });
    });
        } else {
            // The first variant is the template's own drawing, which needs no word.
