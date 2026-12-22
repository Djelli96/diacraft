    if let Some(window) = shown {
        seen.push(("find.window".to_owned(), window.response.rect, true));
    }
    let focus = std::mem::take(&mut d.focus);
    // Find what, with the searches earlier and the Special list.
    ui.horizontal(|ui| {
        ui.add_space(86.0);
        let special = ui.menu_button(RichText::new("Special").font(theme::font(size::LABEL)).color(t.text), |ui| {
            for (words, code) in SPECIALS {
                let item = ui.button(RichText::new(format!("{words}  ({code})")).font(theme::font(size::LABEL)));
                seen.push((format!("find.special.{code}"), item.rect, true));
                if item.clicked() {
                    d.what.push_str(code);
                    d.focus = true;
                    d.current = None;
                    ui.close();
                }
            }
        });
        seen.push(("find.special".to_owned(), special.response.rect, true));
    });
    if d.mode == Mode::Replace {
        ui.horizontal(|ui| {
            for scope in Scope::ALL {
                let enabled = scope != Scope::Selection || has_selection || d.scope == Scope::Selection;
                let r = ui.add_enabled(
                    enabled,
                    egui::RadioButton::new(d.scope == scope, RichText::new(scope.caption()).font(theme::font(size::LABEL)).color(t.text)),
                );
                seen.push((format!("find.scope.{}", scope.name()), r.rect, enabled));
                if r.clicked() && d.scope != scope {
                    d.scope = scope;
                    d.current = None;
                }
            }
        });
        if d.mode == Mode::Find {
            ui.horizontal_wrapped(|ui| {
                for (on, caption, name) in [
                    (&mut d.in_text, "Shape text", "find.in.text"),
                    (&mut d.in_data, "Shape data", "find.in.data"),
                    (&mut d.in_name, "Shape name", "find.in.name"),
                    (&mut d.in_user, "User-defined cell", "find.in.user"),
                ] {
                    let r = ui.checkbox(on, RichText::new(caption).font(theme::font(size::LABEL)).color(t.text));
                    seen.push((name.to_owned(), r.rect, true));
                    if r.changed() {
                        d.current = None;
                    }
                }
            });
        }
    });
        ui.horizontal(|ui| {
            let case = ui.checkbox(&mut d.match_case, RichText::new("Match case").font(theme::font(size::LABEL)).color(t.text));
            seen.push(("find.match_case".to_owned(), case.rect, true));
            seen.push(("find.whole_words".to_owned(), whole.rect, true));
            if case.changed() || whole.changed() {
                d.current = None;
            }
        });
    });
    let colour = if d.line.problem { t.notice_text } else { t.text_dim };
    let words = if d.line.text.is_empty() { "Found in:".to_owned() } else { d.line.text.clone() };
    let said = ui.add(egui::Label::new(RichText::new(&words).font(theme::font(size::LABEL)).color(colour)).wrap());
    said.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &words));
    seen.push(("find.found_in".to_owned(), said.rect, true));
    ui.add_space(2.0);
    ui.horizontal(|ui| {
        let window = ui.ctx().memory(|m| m.area_rect(Id::unique("find_dialog_window")));
        let mut buttons: Vec<(&str, &str, Option<Action>)> = Vec::new();
        if d.mode == Mode::Replace {
            buttons.push(("Replace", "find.replace", Some(Action::Replace)));
            buttons.push(("Replace All", "find.replace_all", Some(Action::ReplaceAll)));
        }
        buttons.push(("Find Next", "find.next", Some(Action::Next)));
        buttons.push(("Close", "find.close", None));
        for (label, name, what) in buttons {
            let ready = !d.what.is_empty() || what.is_none();
            seen.push((name.to_owned(), b.rect, ready));
            if b.clicked() {
                match what {
