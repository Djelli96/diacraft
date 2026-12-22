        self.ui.stencils.zones = None;
        self.waiting_gallery(ui, t, width, stencil, &file);
        let query = if stencil.kind == Kind::Search { String::new() } else { self.ui.stencils.filter.to_lowercase() };
        let mut parts = sections(stencil, &query);
        if stencil.kind == Kind::Search
            && let Some(found) = &self.ui.stencils.search
        {
            fold_results(&mut parts, &found.more);
        }
        let total: usize = parts.iter().map(|p| p.masters.len()).sum();
        let names = name_counts(&stencil.masters);
        let height = ui.available_height().max(0.0);
        let area = Rect::from_min_size(ui.cursor().min, vec2(width, height));
        let mut scroll = egui::ScrollArea::vertical()
            .id_salt("shapes_masters")
            .auto_shrink([false, false])
            .min_scrolled_height(0.0)
            .max_height(height)
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden);
        if let Some(offset) = self.ui.stencils.pane.gallery_jump.take() {
            scroll = scroll.vertical_scroll_offset(offset);
        }
        if std::mem::take(&mut self.ui.stencils.reset_scroll) {
            scroll = scroll.vertical_scroll_offset(0.0);
        }
        let mut rows_top = area.top();
        let notes: Vec<String> = match (stencil.kind, self.ui.stencils.search.as_ref()) {
            (Kind::Search, Some(found)) => found.notes.clone(),
            _ => Vec::new(),
        };
        let mut zones: Option<crate::state::Zones> = None;
        let gallery = scroll.show(ui, |ui| {
            rows_top = ui.cursor().top();
            ui.add_space(PAD);
            if self.session.document().is_none() {
                gallery_message(ui, width, "Create or open a drawing to place shapes.", t);
                ui.add_space(GUTTER);
            }
            if parts.iter().all(|p| p.masters.is_empty() && p.hint.is_none()) {
                self.empty_gallery(ui, t, width, stencil, &notes);
                return;
            }
            let inset = PAD.min(width.max(0.0) * 0.5);
            let usable_width = (width - inset * 2.0).max(0.0);
            if !usable_width.is_finite() || usable_width <= 0.0 {
                return;
            }
            // A real panel fits a 72-point square. Even an artificially narrower surface keeps
            // all cards equally square, instead of stretching or sizing them from their labels.
            let (side, columns) = tile_grid(usable_width, total);
                if let Some(stencil) = part.more {
                    self.more_results_row(ui, t, width, inset, stencil);
                }
            }
            for note in &notes {
                gallery_message(ui, width, note, t);
                ui.add_space(6.0);
            }
            // Where a master let go inside the window changes its group: above the divider it becomes a Quick Shape, below it is one no more.
                let clip = area.intersect(ui.clip_rect());
                zones = Some(crate::state::Zones {
                    stencil: stencil.id.clone(),
                    quick: clip.intersect(clip.with_min_y(top).with_max_y(divider)),
                    rest: clip.intersect(clip.with_min_y(divider)),
                });
            }
        });
        self.ui.stencils.zones = zones;
        self.ui.touch.gallery_offset = (area.top() - rows_top).max(0.0);
        self.note("shapes.gallery", gallery.inner_rect, true);
        let shown = scrollbar::Shown { area, content: gallery.content_size.y, offset: area.top() - rows_top, step: TILE_SIDE + TILE_GAP };
        if let Some((bar, asked)) = scrollbar::scroll_bar(ui, t, shown, "shapes.gallery.scrollbar") {
            self.note("shapes.gallery.scrollbar", bar, true);
            if asked.is_some() {
                self.ui.stencils.pane.gallery_jump = asked;
                ui.ctx().request_repaint();
            }
        }
        if part.divider {
            // The divider between the Quick Shapes and the rest: a thin line, with room above and below.
            let (area, _) = ui.allocate_exact_size(vec2(width, 13.0), Sense::hover());
            ui.painter().hline(area.left() + inset..=area.right() - inset, area.center().y, Stroke::new(1.0, t.separator));
            self.note("shapes.quickDivider", area, true);
        }
        if let Some(heading) = part.heading {
            let (area, _) = ui.allocate_exact_size(vec2(width, 22.0), Sense::hover());
            single_line(
                ui,
                Rect::from_min_max(area.min + vec2(inset, 3.0), pos2(area.right() - inset, area.bottom() - 1.0)),
                heading,
                theme::font_strong(11.5),
                t.text_dim,
            );
            self.note(format!("shapes.group.{heading}"), area, true);
        }
        if let Some(hint) = part.hint {
            let (area, _) = ui.allocate_exact_size(vec2(width, 22.0), Sense::hover());
            single_line(
                ui,
                Rect::from_min_max(area.min + vec2(inset, 3.0), pos2(area.right() - inset, area.bottom() - 1.0)),
                hint,
                theme::font(12.0),
                t.text_dim,
            );
            self.note("shapes.quickHint", area, true);
            self.illustration(ui, crate::Asset::EmptyQuickShapes, 64.0, t);
        }
            self.ui.stencils.pane.grid.row(row.iter().map(|m| m.key()));
        }
        // The room under the tiles: a little before More results, which has its own under it.
        let under = if part.more.is_some() { TILE_GAP } else { PAD };
        for (i, master) in part.masters.iter().enumerate() {
            let r = Rect::from_min_size(
            }
            let unique_name = names.get(master.name.as_str()) == Some(&1);
            self.master_tile(ui, t, r, master, unique_name, part.quick);
        }
        if part.quick {
