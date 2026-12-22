        let mut moved = false;
        for dir in &nav.dirs {
            self.sheet_move_selection(match dir {
                Dir::Up => Then::Up,
                Dir::Down => Then::Down,
                Dir::Left => Then::Left,
                Dir::Right => Then::Right,
            });
            moved = true;
        }
        if let Some(forward) = nav.tab {
            self.sheet_navigate(|view, doc, sel| match sel {
                Some(s) => tab_step(view, doc, s, forward),
                None => corner(view, doc, false),
            });
            moved = true;
        }
        if nav.home || nav.end {
            let last = nav.end;
            self.sheet_navigate(|view, doc, sel| sel.and_then(|s| line_end(view, doc, s, last)));
            moved = true;
        }
        if nav.ctrl_home || nav.ctrl_end {
            let last = nav.ctrl_end;
            self.sheet_navigate(|view, doc, _| corner(view, doc, last));
            moved = true;
        }
        if let Some(down) = nav.page {
            self.sheet_page(down);
            moved = true;
        }
        if let Some(right) = nav.ctrl_page
            && let Some(tab) = self.ui.sheet.tabs.get_mut(active)
        {
            let by = tab.page_w.max(1.0);
            tab.hscroll = (tab.hscroll + if right { by } else { -by }).max(0.0);
            moved = true;
        }
                // A header folds or opens (the command a press on it runs).
                if let Err(e) = self.execute("window.sheetCollapse", &json!({"section": section})) {
                    self.set_notice(&e.to_string());
                }
            } else {
                self.sheet_move_selection(Then::Down);
            }
            moved = true;
        }
        if nav.menu {
            let at = self.sheet_selected_at().unwrap_or_default();
            self.ui.sheet.menu = Some(at);
        }
        if nav.formula {
            self.sheet_formula_key();
        }
        if nav.f2 {
            self.sheet_try_begin(Begin::Text { in_bar: false });
        }
        if nav.delete {
            self.sheet_clear_cell();
        }
            self.sheet_try_begin(Begin::Typing(text));
        }
        if nav.copy {
            self.sheet_copy_formula(ctx);
        }
            self.sheet_paste_formula(text);
        }
        if nav.escape {
            self.ui.sheet.focus = false;
        }
