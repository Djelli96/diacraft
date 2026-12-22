        let head = if run.newer {
            format!("{} compared with {}: {} is the newer.", run.this_name, run.other_name, run.this_name)
        } else {
            format!("{} compared with {}: {} is the older.", run.this_name, run.other_name, run.this_name)
        };
        let r = ui.add(egui::Label::new(RichText::new(head).font(theme::font(size::LABEL)).color(t.text)).wrap());
        self.note("compare.head", r.rect, true);
        let total = if running {
            "Comparing again...".to_owned()
        } else if run.same {
            "The drawings are the same.".to_owned()
        } else {
            format!(
                "{} {}{}",
                run.total,
                if run.total == 1 { "change" } else { "changes" },
                if run.cut { " (the list is cut at a limit)" } else { "" }
            )
        };
        let r = ui.add(egui::Label::new(RichText::new(total).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
        self.note("compare.total", r.rect, true);
        ui.add_space(4.0);
        self.compare_legend(ui, t);
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            for group in GROUPS {
                let count = run.groups.iter().find(|(g, _)| *g == group.id()).map_or(0, |(_, n)| *n);
                let on = !self.ui.compare.hidden.contains(group.id());
                let label = format!("{} {count}", group.words());
                let font = theme::font(size::LABEL);
                let (r, resp) = ui.allocate_exact_size(vec2(widgets::text_width(ui, &label, &font) + 14.0, 22.0), Sense::click());
                widgets::name_toggle(&resp, true, on, &label);
                if on {
                    ui.painter().rect_filled(r, CornerRadius::same(4), t.accent_soft);
                } else {
                    paint_button_bg(ui, r, &resp, true, false, t, 4);
                }
                ui.painter().text(r.center(), Align2::CENTER_CENTER, &label, font, if on { label_colour(t, true) } else { t.text_dim });
                self.note(format!("compare.filter.{}", group.id()), r, true);
                if resp.clicked() {
                    if on {
                        self.ui.compare.hidden.insert(group.id());
                    } else {
                        self.ui.compare.hidden.remove(group.id());
                    }
                }
            }
        });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            for (label, key) in [("Compare Again", "compare.again"), ("Save Results", "compare.save"), ("Close", "compare.close")] {
                let enabled = !running || key == "compare.close";
                self.note(key, b.rect, enabled);
                if b.clicked() {
                    match key {
                        "compare.again" => {
                        }
                        "compare.save" => self.ui.compare.want_save = true,
                        _ => self.close_compare(),
                    }
                }
            }
        });
        ui.add_space(6.0);
        let mut page: Option<Option<u32>> = None;
        let mut shown = 0usize;
        for (at, row) in run.rows.iter().enumerate() {
            if self.ui.compare.hidden.contains(row.group) {
                continue;
            }
            shown += 1;
            let this_page = row.mark.map(|m| m.page).or(row.page.as_ref().map(|p| p.0));
            if page != Some(this_page) {
                page = Some(this_page);
                let name = row.page.as_ref().map_or_else(|| "The drawing".to_owned(), |p| format!("Page {}", p.1));
                ui.add_space(4.0);
                ui.label(RichText::new(name).font(theme::font(size::LABEL)).color(t.text_dim));
            }
            let chosen = self.ui.compare.chosen == Some(at);
            let resp = ui.selectable_label(chosen, RichText::new(&row.words).font(theme::font(size::LABEL)).color(t.text));
            widgets::name_button(&resp, true, &row.words);
            self.note(format!("compare.item.{at}"), resp.rect, true);
            if resp.clicked() {
                let _ = self.execute("window.compareDrawings", &json!({ "choose": at }));
            }
        }
        if run.rows.is_empty() && !run.same {
            ui.add(
                egui::Label::new(
                    RichText::new("The changes are in the counts above: this list holds none of them.")
                        .font(theme::font(size::LABEL))
                        .color(t.text_dim),
                )
                .wrap(),
            );
        } else if shown == 0 && !run.rows.is_empty() {
            ui.add(
                egui::Label::new(RichText::new("Every kind of change is switched off above.").font(theme::font(size::LABEL)).color(t.text_dim))
                    .wrap(),
            );
        }
        for note in &run.notes {
            ui.add_space(4.0);
            ui.add(egui::Label::new(RichText::new(note).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
        }
