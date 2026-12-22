        if gesture.active {
            self.give_keyboard_to_drawing(ctx);
        }
        if !gesture.active && matches!(gesture.mode, Mode::GuidePoint { .. }) {
            let under = self.ui.edit.scene.as_ref().and_then(|s| s.hit(gesture.origin, cx.reach(HIT_REACH))).map(|item| item.id);
            self.set_selection(cx.page, under.into_iter().collect());
        match gesture.on_click {
            // A click on a member of the selected group: the member is selected now (a drag would have moved the group).
                    let mut now = self.ui.edit.selection.clone();
                    if let Some(at) = now.iter().position(|s| *s == id) {
                        now.remove(at);
                    } else {
                        now.push(id);
                    }
                    self.set_selection(cx.page, now);
                }
                if self.ui.edit.tool == Tool::Pointer && matches!(gesture.mode, Mode::Marquee { .. }) {
                    self.note_empty_click(cx, gesture.origin);
                }
            }
        }
