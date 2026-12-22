    ui.horizontal(|ui| {
        let box_width = (ui.available_width() - 84.0).max(80.0);
        widgets::name_button(&edit, true, "Drawing to compare it with");
        if dialog.fresh {
            edit.request_focus();
            dialog.fresh = false;
        }
        if edit.changed() {
            dialog.message = None;
        }
        seen.push(("compare.other".to_owned(), edit.rect, true));
        let b = ui.add(egui::Button::new(RichText::new("Browse...").font(theme::font(size::LABEL))).min_size(vec2(76.0, 24.0)));
        seen.push(("compare.browse".to_owned(), b.rect, true));
        browse = b.clicked();
    });
/// The words of the two Compare types.
fn compare_type_words(org: bool, newer: bool) -> &'static str {
    match (org, newer) {
        (false, true) => "This drawing is newer: show the changes made to it",
        (false, false) => "This drawing is older: show the changes made to the other drawing",
        (true, true) => "My drawing is newer. Show a report of the changes I've made to my drawing.",
        (true, false) => "My drawing is older. Show a report of the changes made to the other drawing.",
    }
}

    ui.add_space(6.0);
    ui.label(RichText::new("Compare type").font(theme::font(size::LABEL)).color(t.text_dim));
    for (newer, key) in [(true, "compare.newer"), (false, "compare.older")] {
        let r = ui.radio(dialog.newer == newer, RichText::new(words).font(theme::font(size::LABEL)).color(t.text));
        seen.push((key.to_owned(), r.rect, true));
        if r.clicked() {
            dialog.newer = newer;
        }
    }
    ui.add_space(4.0);
    if let Some(message) = &dialog.message {
        let said = ui.add(egui::Label::new(RichText::new(message).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
        seen.push(("compare.message".to_owned(), said.rect, true));
        ui.add_space(4.0);
    }
    ui.horizontal(|ui| {
        // The dialog's help button and F1 open the topic's section on the dialog (`help/context.rs`).
        for (label, key, primary) in [("OK", "compare.ok", true), ("Cancel", "compare.cancel", false)] {
            let enabled = !primary || !busy;
            seen.push((key.to_owned(), b.rect, enabled));
            if b.clicked() {
    if !egui::Popup::is_any_open(ctx) {
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
        if dialog.other.trim().is_empty() {
            dialog.message = Some("Choose the drawing to compare it with.".to_owned());
        } else {
