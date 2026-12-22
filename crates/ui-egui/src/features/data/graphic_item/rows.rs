    let resp = ui.add(egui::TextEdit::singleline(text).char_limit(limit).desired_width(width).font(theme::font(size::LABEL)));
    let held = text.clone();
    resp.widget_info(|| egui::WidgetInfo {
        current_text_value: Some(held.clone()),
        ..egui::WidgetInfo::labeled(egui::Role::TextInput, true, spoken)
    });
    if std::mem::take(focus) {
        resp.request_focus();
    }
    seen.push((name.to_owned(), resp.rect, true));
    resp.lost_focus()
}

