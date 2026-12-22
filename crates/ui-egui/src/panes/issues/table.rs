        let selected = self.ui.panes.issues.selected == Some(issue.id);
        let (rect, resp) = ui.allocate_exact_size(vec2(width, 22.0), Sense::click());
        let label = if issue.note.is_empty() { issue.rule.clone() } else { format!("{} ({})", issue.rule, issue.note) };
        widgets::name_toggle(&resp, true, selected, &label);
        // The pane is narrow and the rule's words are cut: the pointer on a row shows them whole, with the category.
        let resp = resp.on_hover_text(format!("{label} ({})", issue.category));
        let dim = issue.ignored || !issue.note.is_empty();
        if selected {
            ui.painter().rect_filled(rect, CornerRadius::same(3), t.accent_soft);
            ui.painter().rect_stroke(rect, CornerRadius::same(3), Stroke::new(1.0, t.accent), StrokeKind::Inside);
        } else if issue.ignored {
            ui.painter().rect_filled(rect, CornerRadius::same(3), t.input_fill);
        } else {
            paint_button_bg(ui, rect, &resp, true, false, t, 3);
        }
        let colour = if dim { t.text_dim } else { label_colour(t, true) };
        let font = theme::font(size::LABEL);
        let clip = ui.painter().with_clip_rect(egui::Rect::from_min_size(rect.min, vec2(rule_w - 2.0, rect.height())));
        clip.text(pos2(rect.left() + 6.0, rect.center().y), Align2::LEFT_CENTER, &label, font.clone(), colour);
        let clip =
            ui.painter().with_clip_rect(egui::Rect::from_min_size(pos2(rect.left() + rule_w, rect.top()), vec2(category_w - 2.0, rect.height())));
        clip.text(pos2(rect.left() + rule_w + 6.0, rect.center().y), Align2::LEFT_CENTER, &issue.category, font.clone(), colour);
        if ignored_column && issue.ignored {
            clip.text(pos2(rect.left() + rule_w + category_w + 6.0, rect.center().y), Align2::LEFT_CENTER, "Yes", font, colour);
        }
        self.note(format!("issues.row.{}", issue.id), rect, true);
        self.issue_menu(&resp, issue.id);
        // The row selected shows its one fix button under it.
        if selected && let Some(fix) = &issue.fix {
            self.issue_fix(ui, t, issue, fix);
        }
            && let Err(e) = self.execute("window.showIssue", &json!({"issue": id}))
        {
            self.set_notice(&crate::panes::alt_text::alt_words(&e));
        }
    let line = if listed.last_validated.is_some() { "No issues." } else { "Choose Check Diagram to list the issues." };
    ui.add(egui::Label::new(RichText::new(line).font(theme::font(size::LABEL)).color(t.text_dim)).wrap());
