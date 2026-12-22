//! The Reports dialog: Review > Reports > Shape Reports (`ShapeReports`).
//!

/// The height of the list of reports, in points: ten rows of 22, one for each of `report::REPORTS`.
const LIST_H: f32 = 10.0 * 22.0 + 4.0;

    /// The id of the report chosen.
    pub(crate) chosen: &'static str,
    /// What the last Run said, when it placed nothing.
    message: Option<String>,
    /// The Run Report step, while it is open (`reports_run.rs`).
impl DiacraftApp {
    /// The id of the report the Reports dialog has chosen (`None`: it is closed). For the window state, tests and agents.
        self.ui.reports_dialog.as_ref().map(|d| d.chosen)
    }

    /// The words the Reports dialog shows after a Run that placed nothing.
        self.ui.reports_dialog.as_ref().and_then(|d| d.message.as_deref())
    }

    /// What the Run Report step holds, `{format, path, separator, pages, message}`, or `null` while it is not open.
    }

    /// Opens the dialog on `report` (an id or a name of `report.list`), else on the first report; one that is open chooses `report` when one is named.
    pub(crate) fn open_reports_dialog(&mut self, report: Option<&str>) -> std::result::Result<(), String> {
        let named = match report {
            Some(key) => Some(diacraft_engine::report::find(key).ok_or_else(|| format!("there is no report `{}`", diacraft_engine::shown(key, 64)))?),
            None => None,
        };
        let first = diacraft_engine::report::REPORTS.first().map_or("inventory", |r| r.id);
        match self.ui.reports_dialog.as_mut() {
            Some(dialog) => {
                if let Some(r) = named {
                    dialog.chosen = r.id;
                    dialog.message = None;
                    dialog.step = None;
                }
            }
            None => self.ui.reports_dialog = Some(ReportsDialog { chosen: named.map_or(first, |r| r.id), message: None, step: None }),
        }
        Ok(())
    }

    pub(crate) fn close_reports_dialog(&mut self) {
        self.ui.reports_dialog = None;
    }

    /// Run: opens the Run Report step for the report chosen, with the choices kept from the last run.
    pub(crate) fn open_run_step(&mut self) {
        let Some(chosen) = self.ui.reports_dialog.as_ref().map(|d| d.chosen) else { return };
        let name = diacraft_engine::report::find(chosen).map_or("Report", |r| r.name);
        if let Some(dialog) = self.ui.reports_dialog.as_mut() {
            dialog.message = None;
            dialog.step = Some(step);
        }
    }

    /// Says `words` where the dialog says what a run did: in the step when it is open, else under the list.
    fn say_in_dialog(&mut self, words: String) {
        if let Some(dialog) = self.ui.reports_dialog.as_mut() {
            match dialog.step.as_mut() {
                Some(step) => step.message = Some(words),
                None => dialog.message = Some(words),
            }
        }
    }

    /// OK with Table on the page: the chosen report on the page on view, its table placed at the page's centre. A report that matches nothing leaves the dialog open with its words.
    pub(crate) fn run_reports_table(&mut self) {
        let Some(chosen) = self.ui.reports_dialog.as_ref().map(|d| d.chosen) else { return };
        let Some(page) = self.current_page() else { return };
        match self.execute("report.run", &json!({"report": chosen, "page": page, "place": true})) {
            Ok(answer) => match placed(&answer) {
                Some(id) => {
                    self.close_reports_dialog();
                    self.ui.report_run.csv = false;
                    self.select(&[id]);
                    let name = answer["name"].as_str().unwrap_or("report");
                    let rows = answer["rows"].as_array().map_or(0, Vec::len);
                    let mut said = format!("Placed the {name}: {rows} {}.", if rows == 1 { "row" } else { "rows" });
                    if answer["cut"].as_bool() == Some(true) {
                        said.push_str(" The report stopped at a limit.");
                    }
                    // The command that placed the table took the notice away: this one is set after it.
                    self.set_notice(&said);
                }
                None => {
                    let words = answer["message"].as_str().unwrap_or("Nothing on the page matches the report.").to_owned();
                    self.say_in_dialog(words);
                }
            },
            Err(e) => self.say_in_dialog(e.to_string()),
        }
    }

    pub(crate) fn reports_dialog(&mut self, ctx: &Context, t: Tokens) {
        let screen = ctx.content_rect();
        let width = (screen.width() - 60.0).clamp(260.0, 460.0);
        let list_h = (screen.height() - 300.0).clamp(88.0, LIST_H);
        let can_browse = self.can_browse_report();
        // Enter is OK in the step, but not while a box has the keyboard: there Enter ends the typing (looked at before the box is drawn, as the Zoom dialog does).
        let typing = ctx.text_edit_focused();
        let Some(mut dialog) = self.ui.reports_dialog.take() else { return };
        // The answer of the Save dialog behind Browse, when it comes.
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let modal = egui::Modal::new(Id::unique("reports_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
        // Escape leaves the step, and then the dialog.
        let in_step = dialog.step.is_some();
        if asked.cancel {
            dialog.step = None;
        }
        self.ui.reports_dialog = Some(dialog);
            self.open_run_step();
        } else if asked.browse {
            self.browse_report_file(ctx);
        } else if asked.ok && !asked.cancel {
            self.run_report_step(ctx);
        }
    }
}

    ui.label(RichText::new("Reports").font(theme::font(size::TAB + 1.0)).color(t.text));
    ui.add_space(6.0);
    ui.label(RichText::new("Report").font(theme::font(size::LABEL)).color(t.text_dim));
    ui.style_mut().spacing.scroll = egui::style::ScrollStyle::solid();
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 2.0;
                for report in diacraft_engine::report::REPORTS {
                    seen.push((format!("reports.item.{}", report.id), r.rect, true));
                    if r.clicked() {
                        dialog.chosen = report.id;
                        dialog.message = None;
                    }
                    if r.double_clicked() {
                        run = true;
                    }
                }
    seen.push(("reports.list".to_owned(), list.inner_rect, true));
    ui.add_space(6.0);
    if let Some(report) = diacraft_engine::report::find(dialog.chosen) {
        ui.label(RichText::new("Description").font(theme::font(size::LABEL)).color(t.text_dim));
        let said = ui.add(egui::Label::new(RichText::new(report.description).font(theme::font(size::LABEL)).color(t.text)).wrap());
        seen.push(("reports.description".to_owned(), said.rect, true));
        let columns: Vec<&str> = report.columns.iter().map(|c| c.label).collect();
        seen.push(("reports.columns".to_owned(), listed.rect, true));
    }
    ui.add_space(4.0);
    if let Some(message) = &dialog.message {
        let said = ui.add(egui::Label::new(RichText::new(message).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
        seen.push(("reports.message".to_owned(), said.rect, true));
        ui.add_space(4.0);
    }
        for (label, key, primary) in [("Run", "reports.run", true), ("Close", "reports.close", false)] {
            let b = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
            seen.push((key.to_owned(), b.rect, true));
            if b.clicked() {
    if !egui::Popup::is_any_open(ctx) {
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
    if let Some(step) = dialog.step.as_mut() {
        step.take_pick(ctx);
    }
/// The table a run placed, from its answer.
fn placed(answer: &Value) -> Option<u32> {
    answer.get("id").and_then(Value::as_u64).and_then(|id| u32::try_from(id).ok())
}
