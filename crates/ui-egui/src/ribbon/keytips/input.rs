    // Whether the last key pressed was taken: the character that comes with it is not typed either, though the key may have closed the boxes.
    let mut ate = false;
    let mut kept = Vec::with_capacity(events.len());
    for event in std::mem::take(events) {
        match &event {
            Event::Key { key, pressed, repeat, modifiers, .. } if is_alt(*key) => {
                if !pressed {
            }
            Event::Key { key, physical_key, pressed: true, modifiers, .. }
            {
                // The browser's chord. A web page is not told that a key repeats, so a second press with no release between is one.
                }
                ate = true;
                continue;
            }
            Event::Key { key, physical_key, pressed: false, .. }
                if physical_key.unwrap_or(*key) == Key::Period || matches!(key, Key::ControlLeft | Key::ControlRight) =>
            {
            }
            Event::Key { key, pressed: true, .. } if modifiers_wait && is_other_modifier(*key) => {
                // Shift with Option is a tap of its own: its press spoils none.
                if ate {
                    ctx.request_repaint();
                    continue;
                }
            }
            Event::Text(_) | Event::Paste(_) | Event::Copy | Event::Cut | Event::Ime(_) => {
                // A menu a key opened may hold a box to type in (a colour): that box has them.
            Event::PointerButton { pressed: true, .. } => {
                // A click closes the boxes, and does what it would do anyway.
        let request = ActionRequest { action, target_tree: TreeId::ROOT, target_node: id.accesskit_id(), data: None };
        kept.push(Event::AccessKitActionRequest(request));
        ctx.request_repaint();
    }
