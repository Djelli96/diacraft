    let line = ui.separator();
    app.note(format!("menu.{}", item.id), line.rect, false);
    // Paste as Hyperlink is quiet for a clipboard that holds nothing it links to: the open menu lists the clipboard's formats (`paste_hyperlink.rs`).
    if item.command == Some("window.pasteAsHyperlink") {
        app.keep_link_probe(ui.ctx());
    }
    let enabled = ctl_enabled(app, item);
    let checked = item.kind == Kind::Check && app.check_state(item);
    // A row that stands for a style or an alignment of the text (the mini toolbar's Align Text menu) is marked as the ribbon's button is pressed.
    let current = pickers::is_current(app, item) || (item.press != Press::None && app.ctl_pressed(item) == Pressed::On);
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), if enabled { Sense::click() } else { Sense::hover() });
    let words = item.caption();
    if item.kind == Kind::Check {
        widgets::name_check(&resp, enabled, checked, words);
    } else if current {
        widgets::name_toggle(&resp, enabled, true, words);
    } else {
        widgets::name_button(&resp, enabled, words);
    }
    paint_button_bg(ui, rect, &resp, enabled, current, &cx.t, 3);
    let painter = ui.painter();
    let mut text_x = rect.left() + 30.0;
    if item.kind == Kind::Check {
        let b = Rect::from_center_size(pos2(rect.left() + 12.0, rect.center().y), vec2(13.0, 13.0));
        // The box of the ribbon's check boxes (`draw_small`): the accent filled with a tick when it is on.
        painter.rect(
            b,
            CornerRadius::same(2),
            if checked { cx.t.accent } else { cx.t.input_fill },
            Stroke::new(1.0, if enabled { cx.t.input_border } else { cx.t.text_disabled }),
            StrokeKind::Inside,
        );
        if checked {
            let (a, m, z) = (b.left_top() + vec2(2.5, 6.5), b.left_top() + vec2(5.5, 9.5), b.left_top() + vec2(10.5, 3.5));
            painter.line_segment([a, m], Stroke::new(1.6, cx.t.accent_text));
            painter.line_segment([m, z], Stroke::new(1.6, cx.t.accent_text));
        }
    } else if item.sample != Sample::Icon {
        let area = Rect::from_min_size(pos2(rect.left() + 8.0, rect.top()), vec2(pickers::SAMPLE_W, rect.height()));
        pickers::paint_sample(painter, area, item.sample, &cx.t, enabled);
        text_x = area.right() + 10.0;
    } else {
        icons::paint(painter, Rect::from_center_size(pos2(rect.left() + 14.0, rect.center().y), Vec2::splat(16.0)), item.icon, &cx.t, enabled);
    }
        || matches!(
            item.body,
            Body::VariantColours | Body::ThemeEffects | Body::ThemeConnectors | Body::RuleSets | Body::RuleSources | Body::LinkedRows
        )
    // The page shows what the row would do while the pointer rests on it (`gallery_preview.rs`).
    if let Some(command) = item.command {
    }
    if opens_menu {
        // A menu inside a menu opens beside its row. It is as tall as the window lets it be, and in a window too short for it, it scrolls with a bar that
        // is always drawn: egui's own bar shows only under the pointer, so a person saw no sign of the rows below.
            // The list opens on the side of its parent that has room for it, never over the parent (`submenu_placement`). egui opens a submenu to the right of its row (to the
            // left in a right-to-left interface) and falls back by whether the whole popup fits the window: the interface's direction is turned for this one popup to say which
            // side is wanted, and put back, and the arrow keys then open and close it by the side it is on.
            let wanted = menu_width(ui, item.items, false).max(match (item.body, item.palette) {
            let (scroll, margin) = (egui::style::ScrollStyle::solid().allocated_width(), egui::Frame::menu(ui.style()).total_margin().sum().x);
            let native = ui.style().right_to_left;
            ui.style_mut().right_to_left = side == Side::Left;
                ui.style_mut().spacing.scroll = egui::style::ScrollStyle::solid();
                // egui paints the bar's handle in the fill of an idle widget, which the theme makes the list's own white: the handle takes the input border's
                // grey, so that it shows. (The rows paint themselves from the tokens and use no egui widget.)
                ui.visuals_mut().widgets.inactive.bg_fill = cx.t.input_border;
                // (Room for the scroll bar a long list has.) A list cut to the room beside its parent keeps the rows' labels inside it (`menu_row` elides them).
                let wide = wanted.min((popup_w - scroll - margin).max(0.0));
                ui.set_width(wide + ui.spacing().scroll.allocated_width());
                // As tall as its rows, up to `height`. Not cut to the room under the row the menu opened from (what the popup's last size leaves it): a
                // list taller than that is moved up to fit the window, as any menu is.
                let height = submenu_height(ui.ctx().content_rect().height());
                egui::ScrollArea::vertical().max_height(height).min_scrolled_height(height).auto_shrink([true, true]).show(ui, |ui| {
                    if item.body == Body::VariantColours {
                    }
                    // The arrow keys bring the row the focus comes to into view.
                    menu_scroll::follow_focus(ui);
                });
            });
            ui.style_mut().right_to_left = native;
        }
        app.keep_split_choice(item);
        app.run_ribbon_command(ui.ctx(), item);
        chosen(app, ui);
    }
