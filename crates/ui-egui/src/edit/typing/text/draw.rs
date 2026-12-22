        let menu_up = self.text_menu_up(ctx);
        let in_a_menu = self.keytips_in_menu() || menu_up || self.mini_has_focus(ctx);
        let by_finger = self.ui.touch.in_use();
        let t = Tokens::get(ctx);
        let target = editing.target();
        let field = text_field_id(editing.id);
        let handed = editing.asked.take().map(|asked| asked.hand_over(ctx, field, editing.selection));
        let review = editing.review;
        if !review && !editing.fresh && ctx.input(|i| shows_caret(i, editing.rect)) {
            editing.armed = true;
        }
        if !editing.fresh
            && !ctx.memory(|m| m.has_focus(field))
            && let Some(kept) = editing.selection
        {
            text_menu::select_again(ctx, field, kept);
        }
        ctx.memory_mut(|m| {
            if menu_up || review {
                m.surrender_focus(field);
            } else if m.focused() != Some(field) && !other_text_field && !in_a_menu {
                m.request_focus(field);
            }
        });
        let first_frame = editing.fresh;
        if editing.fresh {
            let range = match editing.initial {
                Some((from, to)) => CCursorRange::two(CCursor::new(from), CCursor::new(to)),
                None => CCursorRange::select_all_str(&editing.text),
            };
            let [from, to] = range.sorted_cursors();
            editing.selection = Some((from.index.0, to.index.0));
        if let (Some(_), Some(shown)) = (look, editing.shown.as_ref()) {
            bidi_text::logical_home_and_end(ctx, field, &shown.galley);
        }
        follow_menu_asking(ctx, editing);
        let ppi = cx.view.scale() as f32;
        let shown = editing.shown.as_ref().map(|shown| (&*shown.galley, shown.at));
        let pressed_at = text_menu::selection_after_right_press(ctx, editing.rect, shown, editing.selection);
            ui.set_min_width(width);
            ui.set_max_width(width);
            // egui paints the teal caret. The canvas paints the selection under the letters.
            let visuals = ui.visuals_mut();
            visuals.selection.stroke = Stroke::NONE;
            let mut light: Arc<[bool]> = Arc::from(Vec::new());
            let out = {
                    }
                    // A block that cannot be laid out: egui's own layout, seen.
                    .frame(Frame::NONE)
                    .margin(Margin::ZERO)
                    .desired_width(width)
                    .desired_rows(1)
                    .char_limit(MAX_TEXT_CHARS)
            out.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::MultilineTextInput, true, "Shape text"));
            // (Kept when the box is not focused for a frame, as it is in the one where a press on the ribbon takes the keyboard.)
            if let Some(range) = out.cursor_range {
                editing.keep_selection(ui.ctx(), range);
            }
            }
            let typing = !ui.ctx().input(|i| i.events.iter().any(undoes));
            editing.proof.follow(&editing.text, editing.selection, typing);
            // The block as it stands with what the box holds now: a block sized from its text moves as it is typed into.
                ui.ctx().request_repaint();
            }
            // Where the galley's own origin is: the text edit paints it at `galley_pos` less the left of the galley's rectangle.
            let caret = out.cursor_range.map(|range| range.primary);
            // The area's initial sizing pass hides its widgets. Paint just the insertion point on its normal layer until TextEdit can paint it.
            if ui.is_sizing_pass()
                && editing.armed
                && let Some(caret) = caret
            {
                let rect = out.galley.pos_from_cursor(caret).translate(origin.to_vec2());
                let painter = ctx.layer_painter(ui.layer_id()).with_clip_rect(cx.area);
                egui::text_selection::visuals::paint_text_cursor(ui, &painter, rect, 0.0);
            }
        text_copy::take_back(ctx, handed);
        if first_frame && by_finger {
        for (n, rect) in chips.into_iter().enumerate() {
            self.note(format!("shape.text.field.{n}"), rect, false);
        }
            self.copy_label_text(ctx, &taken);
        }
        self.mark_the_text(ctx, drawn);
