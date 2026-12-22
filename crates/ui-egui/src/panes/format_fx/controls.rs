    /// A labelled number box in percent over a slider, which sends `key` of `format.shape` (the fill's or the line's transparency). The box sends on Enter, and the slider
    /// shows its value on the page as it is dragged, in one undo step.
        let shown = match mix {
            Mix::One(h) => Some(percent_text(h)),
            _ => None,
        };
        let shapes = self.format_target();
        let target = shapes.as_ref().map(|(page, ids)| Target { page: *page, ids });
        self.pane_field(ui, t, Field { label, name, shown, enabled, why_not: Some("Nothing is selected"), target });
        if let Mix::One(hundredths) = mix {
            let percent = hundredths as f64 / 100.0;
            let (down, up) = room(percent);
            if let Some(step) = self.step_buttons(ui, name, (enabled && down, enabled && up), ("Less transparent", "More transparent")) {
                self.pane_send("format.shape", json!({ key: stepped(percent, step) }));
            }
        }
        let mut value = match mix {
            Mix::One(h) => h as f64 / 100.0,
            _ => 0.0,
        };
    }

    /// A slider from 0 to 100 percent under a field: `command` is sent with `{param: value}` while it is dragged (`live_send`). `extra` is a JSON object of other parameters
    /// the command is sent with, `""` for none.
        ui.horizontal(|ui| {
            ui.add_space(LABEL_W + ui.spacing().item_spacing.x);
            ui.spacing_mut().slider_width = (ui.available_width() - 12.0).clamp(60.0, 170.0);
            Self::slider_colours(ui, t);
            let resp =
                ui.add_enabled(enabled, egui::Slider::new(value, 0.0..=100.0).show_value(false).step_by(1.0).clamping(egui::SliderClamping::Edits));
            self.note(name.to_owned(), resp.rect, enabled);
            resp.widget_info(|| egui::WidgetInfo::slider(enabled, *value, "Transparency"));
            if enabled {
                let mut params = serde_json::from_str::<Value>(extra).ok().filter(Value::is_object).unwrap_or_else(|| json!({}));
                if let Some(map) = params.as_object_mut() {
                    map.insert(param.to_owned(), json!(*value));
                }
                self.slider_send(&resp, name, command, &params);
            }
        });
    }

        // What the box shows is kept with what the fields show, for `pane_field_text` and `ui.inspect`.
        self.note_shown(name, shown.as_deref().unwrap_or(""));
        ui.horizontal(|ui| {
            label_column(ui, t, label, enabled);
            let width = (ui.available_width() - 6.0).clamp(60.0, 170.0);
            let (rect, resp) = ui.allocate_exact_size(vec2(width, 22.0), if enabled { Sense::click() } else { Sense::hover() });
            widgets::name_button(&resp, enabled, label);
            ui.painter().rect(rect, CornerRadius::same(3), t.input_fill, Stroke::new(1.0, t.input_border), StrokeKind::Inside);
            let clip = ui.painter().with_clip_rect(Rect::from_min_max(rect.min, pos2(rect.right() - 16.0, rect.max.y)));
            clip.text(
                pos2(rect.left() + 6.0, rect.center().y),
                Align2::LEFT_CENTER,
                shown.as_deref().unwrap_or(""),
                theme::font(size::LABEL),
                label_colour(t, enabled),
            );
            self.note(name.to_owned(), rect, enabled);
            if enabled {
                egui::Popup::menu(&resp).close_behavior(egui::PopupCloseBehavior::CloseOnClick).show(|ui| {
                    ui.set_width(width.max(150.0));
                    egui::ScrollArea::vertical().max_height(300.0).auto_shrink([true, true]).show(ui, |ui| {
                        for (n, (text, params)) in items.iter().enumerate() {
                            let marked = shown.as_deref() == Some(text.as_str());
                            let r = ui.add(egui::Button::selectable(marked, egui::RichText::new(text).font(theme::font(size::LABEL)).color(t.text)));
                            self.note(format!("{name}.{n}"), r.rect, true);
                            if r.clicked() {
                                self.pane_send(command, params.clone());
                            }
                        }
                    });
                });
            }
        });
    }
/// A percentage a field shows: `35%`.
fn percent_text(hundredths: i64) -> String {
    format!("{}%", number_text(hundredths as f64 / 100.0))
