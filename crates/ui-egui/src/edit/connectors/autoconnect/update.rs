        let selection = self.ui.edit.selection.as_slice();
        if self.ui.edit.auto.flyout.as_ref().is_some_and(|f| f.keyboard && selection != [f.from]) {
            self.ui.edit.auto.flyout = None;
        }
        let finger = self.finger_arrow_shape(cx.page);
        let target = finger.or_else(|| inside.and_then(|at| self.auto_target(cx, at, over.is_some() || dragging_tile)));
        let auto = &mut self.ui.edit.auto;
        match (target, auto.hover.as_mut()) {
            (Some(id), Some(h)) if h.id == id => {}
            (Some(id), _) => {
                auto.hover = Some(Hover { id, since: now, shown: false });
                // The pointer's flyout goes with the shape it was on; the keyboard's belongs to the selection and stays.
                if !auto.flyout.as_ref().is_some_and(|f| f.keyboard) {
                    auto.flyout = None;
                }
            }
            (None, _) => {
                auto.hover = None;
                if !auto.flyout.as_ref().is_some_and(|f| f.keyboard) {
                    auto.flyout = None;
                }
            }
        }
        if let Some(h) = auto.hover.as_mut() {
            let due = finger == Some(h.id) || now >= h.since + ARROWS_DELAY;
            h.shown = due;
            if !due {
                ctx.request_repaint_after(h.since + ARROWS_DELAY - now);
            }
        }
        let Some(hover) = auto.hover.filter(|h| h.shown) else {
            self.auto_register_flyout(ui, cx);
        };
        let all = self.ui.edit.scene.as_ref().and_then(|s| s.get(hover.id)).map(|i| self.arrows_for(i, cx));
        let Some(all) = all else {
            self.ui.edit.auto.hover = None;
        };
        for a in &all {
            self.note(format!("autoconnect.arrow.{}", a.side.word()), a.hit, true);
        }
        let on_arrow = inside.and_then(|at| all.iter().find(|a| a.hit.contains(at)).map(|a| a.side));
        let in_flyout = inside.is_some_and(|at| self.ui.edit.auto.flyout.as_ref().is_some_and(|f| f.open && f.rect.contains(at)));
        let held = auto.flyout.as_ref().map(|f| (f.side, f.from, f.keyboard));
        match (on_arrow, held) {
            // The pointer is on the arrow whose flyout it is: the grace starts again.
                if let Some(f) = auto.flyout.as_mut() {
                    f.left = None;
                }
            }
            // The keyboard's flyout is open: it has the person's attention, and the pointer makes none of its own until it is done (a tile it passes over is still current).
            (_, Some((_, _, true))) => {}
            (Some(side), _) => {
                auto.flyout = Some(Flyout {
                    side,
                    since: now,
                    open: false,
                    left: None,
                    keyboard: false,
                    masters: Vec::new(),
                    arts: Vec::new(),
                    outlines: Vec::new(),
                    rect: Rect::NOTHING,
                    tiles: Vec::new(),
                    current: None,
                    ghost: None,
                    asked: Vec::new(),
                });
            }
            (None, Some((_, _, false))) => {
                let left = match auto.flyout.as_mut() {
                    Some(f) if in_flyout => {
                        f.left = None;
                        None
                    }
                    Some(f) => Some(*f.left.get_or_insert(now)),
                    None => None,
                };
                if let Some(since) = left {
                    if now >= since + FLYOUT_GRACE {
                        auto.flyout = None;
                    } else {
                        ctx.request_repaint_after(since + FLYOUT_GRACE - now);
                    }
                }
            }
            _ => {}
        }
        let wants_open = auto.flyout.as_ref().filter(|f| !f.open && !f.keyboard).map(|f| f.since + FLYOUT_DELAY);
        if let Some(due) = wants_open {
            if now >= due {
                if let Some(f) = self.ui.edit.auto.flyout.as_mut() {
                    f.open = true;
                    (f.masters, f.arts, f.outlines) = (offer.masters, offer.arts, offer.outlines);
                }
                // A stencil with nothing to offer shows no flyout.
                if self.ui.edit.auto.flyout.as_ref().is_some_and(|f| f.masters.is_empty()) {
                    self.ui.edit.auto.flyout = None;
                }
            } else {
                ctx.request_repaint_after(due - now);
            }
        }
