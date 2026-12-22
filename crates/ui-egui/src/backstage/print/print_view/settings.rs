    // Print, or Cancel while it goes.
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(124.0, 48.0), Sense::hover());
        if running {
            let resp = ui.interact(r, ui.scope_id().with("print_cancel"), Sense::click());
            name_button(&resp, true, "Cancel");
            paint_button_bg(ui, r, &resp, true, false, t, 6);
            ui.painter().rect_stroke(r, CornerRadius::same(6), Stroke::new(1.0, t.input_border), StrokeKind::Inside);
            ui.painter().text(r.center(), Align2::CENTER_CENTER, "Cancel", theme::font(size::TAB + 1.0), t.text);
            let label = if to_pdf { "Save as PDF" } else { "Print" };
            let resp = ui.interact(r, ui.scope_id().with("print_start"), if enabled { Sense::click() } else { Sense::hover() });
            name_button(&resp, enabled, label);
            let fill = match (enabled, resp.hovered()) {
                (false, _) => t.panel_header_fill,
                (true, true) => t.accent_hover,
                (true, false) => t.accent,
            };
            ui.painter().rect_filled(r, CornerRadius::same(6), fill);
            ui.painter().text(
                r.center(),
                Align2::CENTER_CENTER,
                label,
                theme::font(size::TAB + 2.0),
                if enabled { t.accent_text } else { t.text_disabled },
            );
            }
        }
        ui.add_space(8.0);
        // Copies: less, the number, more.
        ui.vertical(|ui| {
            ui.label(egui::RichText::new("Copies").font(theme::font(size::LABEL)).color(t.text_dim));
            let (row, _) = ui.allocate_exact_size(vec2(96.0, 26.0), Sense::hover());
            let editable = !to_pdf && !running;
            let (down, up) =
                (Rect::from_min_size(row.min, vec2(26.0, 26.0)), Rect::from_min_size(row.right_top() - vec2(26.0, 0.0), vec2(26.0, 26.0)));
            }
            let colour = widgets::label_colour(t, editable);
            ui.painter().text(row.center(), Align2::CENTER_CENTER, copies.to_string(), theme::font(size::TAB + 1.0), colour);
            // Its key puts the keyboard on More copies, or on Fewer copies once there are as many as there can be.
            let button = if copies < MAX_COPIES { "print.copies.up" } else { "print.copies.down" };
    // The printer.
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new("Printer").font(theme::font(size::TAB)).color(t.text));
            let (r, _) = ui.allocate_exact_size(vec2(64.0, 20.0), Sense::hover());
            let resp = ui.interact(r, ui.scope_id().with("print_refresh"), Sense::click());
            ui.painter().text(
                r.center(),
                Align2::CENTER_CENTER,
                "Refresh",
                theme::font(size::LABEL),
                if enabled { t.accent } else { t.text_disabled },
            );
    // The settings: Print What, then Custom Print's pages.
    ui.label(egui::RichText::new("Settings").font(theme::font(size::TAB)).color(t.text));
    ui.add_space(4.0);
    ui.add_space(8.0);
    ui.label(egui::RichText::new("Two-sided printing").font(theme::font(size::LABEL)).color(t.text_dim));
    let mut items: Vec<(Duplex, Rect)> = Vec::new();
    let width = (ui.available_width() - 4.0).max(60.0);
    let combo = ui
        .add_enabled_ui(for_printer, |ui| {
            egui::ComboBox::from_id_salt("print_duplex")
                .selected_text(egui::RichText::new(duplex.label()).font(theme::font(size::LABEL)))
                .width(width)
                .show_ui(ui, |ui| {
                    for d in Duplex::ALL {
                        let r = ui.selectable_value(&mut duplex, d, egui::RichText::new(d.label()).font(theme::font(size::LABEL)));
                        items.push((d, r.rect));
                    }
                })
        })
        .inner;
    let combo_enabled = for_printer;
    combo.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, combo_enabled, "Two-sided printing"));
    // What the page says of its paper.
    ui.label(egui::RichText::new("Paper").font(theme::font(size::TAB)).color(t.text));
    ui.add_space(2.0);
    match plan {
        Ok(plan) => {
                ui.add(egui::Label::new(egui::RichText::new(line).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
            }
        }
        Err(why) => {
            ui.add(egui::Label::new(egui::RichText::new(why).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
        }
    }
    ui.add_space(2.0);
    ui.add(
        egui::Label::new(
            egui::RichText::new("Paper, orientation, margins and scale are the page's own: Page Setup changes them.")
                .font(theme::font(size::GROUP))
                .color(t.text_disabled),
        )
        .wrap(),
    );
    // The page's own paper, orientation and scale are changed in the Page Setup dialog, which opens over this view. Edit Header & Footer
    // comes first, as R23 has them, and opens the separate document-wide print settings.
    ui.add_space(4.0);
    let (header_footer, set_up) = ui
        .horizontal_wrapped(|ui| {
            let header_footer = ui
                .add_enabled(
                    can_edit_header_footer,
                )
                .disabled_menu_tip("Open a drawing to edit its print header and footer.");
            let set_up = ui.add_enabled(
                can_set_up,
                egui::Button::new(egui::RichText::new("Page Setup...").font(theme::font(size::LABEL))).min_size(egui::vec2(110.0, 24.0)),
            );
            (header_footer, set_up)
        })
        .inner;
        ui.add_space(10.0);
        ui.add(egui::Label::new(egui::RichText::new(outcome).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
    }
