    // Where the sheet is: the whole of it in the area, or at the zoom the person set, moved by what they dragged.
    // Beside a map of the sheets there is room for it, where the preview is wide enough to spare it: the sheet fits what is left.
    let room = Rect::from_min_max(area.min + vec2(PAD, PAD), area.max - vec2(PAD + gutter, PAD));
    let fit = f64::from(room.width().max(20.0) / sheet.width as f32).min(f64::from(room.height().max(20.0) / sheet.height as f32));
    let (w, h) = (sheet.width as f32 * points_per_inch as f32, sheet.height as f32 * points_per_inch as f32);
    let slack = vec2(((w - room.width()) / 2.0).max(0.0), ((h - room.height()) / 2.0).max(0.0));
    let drag = ui.interact(area, ui.scope_id().with("print_drag"), Sense::drag());
    if drag.dragged() {
    let sheet_rect = Rect::from_center_size(at, vec2(w, h));
    let painter = ui.painter().with_clip_rect(area);
    painter.rect_filled(sheet_rect.translate(vec2(3.0, 4.0)), CornerRadius::ZERO, t.page_shadow);
    painter.rect(sheet_rect, CornerRadius::ZERO, t.page_fill, Stroke::new(1.0, t.page_border), StrokeKind::Inside);
    let to_screen =
        |x: f64, y: f64| pos2(sheet_rect.left() + x as f32 * points_per_inch as f32, sheet_rect.top() + y as f32 * points_per_inch as f32);
            &[printable.left_top(), printable.right_top(), printable.right_bottom(), printable.left_bottom(), printable.left_top()],
            Stroke::new(1.0, t.grid_major),
            4.0,
            3.0,
        ));
    }
    // The map of the sheets of the page, when it takes more than one.
    if page_plan.sheets.len() > 1 {
    // Under the preview.
    let bar = Rect::from_min_max(pos2(pane.left(), pane.bottom() - BAR_H), pane.right_bottom());
    // The keys that turn the sheets, when no field has the keyboard.
    if !ctx.text_edit_focused() && count > 1 {
        let (prev, next) = ctx.input_mut(|i| {
            (
                i.consume_key(egui::Modifiers::NONE, egui::Key::PageUp) || i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowLeft),
                i.consume_key(egui::Modifiers::NONE, egui::Key::PageDown) || i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight),
            )
        });
        if prev {
