//! The Reports dialog: Review > Reports > Shape Reports (`ShapeReports`).
//!
//! **What it is.** DiaCraft's own dialog over its nine report definitions (`report.list`): a list of the reports by name, the description of the
//! one chosen and its columns, and **Run** and **Close**. Run calls `report.run` with `place: true` on the page on view, so the table lands at the
//! page's centre as one undo step, is selected, and the dialog closes with a notice of what was placed. A report that matches nothing on the page
//! says so in the dialog, which stays open and changes nothing. Close and Escape change nothing; Enter is Run.
//!
//! **What it is not.** The reference's dialog also has New, Modify, Remove and Browse, a choice of the drawing's own reports, and a second dialog
//! that writes the report to a workbook, a web page, an XML file or a shape that holds a workbook. DiaCraft has none of these: its reports are
//! the nine it ships, the table is its own figure, and nothing is written to a file. The help topic says so.

use egui::{Context, Id, Key, Modifiers, RichText, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::theme::{self, Tokens, size};

/// The Reports dialog while it is open.
pub struct ReportsDialog {
    /// The id of the report chosen.
    pub(crate) chosen: &'static str,
    /// What the last Run said, when it placed nothing.
    message: Option<String>,
}

/// The height of the list of reports, in points: nine rows of 22.
const LIST_H: f32 = 9.0 * 22.0 + 4.0;

impl DiacraftApp {
    /// The id of the report the Reports dialog has chosen (`None`: it is closed). For the window state, tests and agents.
    pub fn reports_dialog_choice(&self) -> Option<&'static str> {
        self.ui.reports_dialog.as_ref().map(|d| d.chosen)
    }

    /// The words the Reports dialog shows after a Run that placed nothing.
    pub fn reports_dialog_message(&self) -> Option<&str> {
        self.ui.reports_dialog.as_ref().and_then(|d| d.message.as_deref())
    }

    /// Opens the dialog on `report` (an id or a name of `report.list`), else on the first report; one that is open chooses `report` when one is named.
    pub(crate) fn open_reports_dialog(&mut self, report: Option<&str>) -> std::result::Result<(), String> {
        let named = match report {
            Some(key) => Some(diacraft_engine::report::find(key).ok_or_else(|| format!("there is no report `{}`", diacraft_engine::shown(key, 64)))?),
            None => None,
        };
        let first = diacraft_engine::report::REPORTS.first().map_or("door-schedule", |r| r.id);
        match self.ui.reports_dialog.as_mut() {
            Some(dialog) => {
                if let Some(r) = named {
                    dialog.chosen = r.id;
                    dialog.message = None;
                }
            }
            None => self.ui.reports_dialog = Some(ReportsDialog { chosen: named.map_or(first, |r| r.id), message: None }),
        }
        Ok(())
    }

    pub(crate) fn close_reports_dialog(&mut self) {
        self.ui.reports_dialog = None;
    }

    /// Run: the chosen report on the page on view, its table placed at the page's centre. A report that matches nothing leaves the dialog open with its words.
    fn run_reports_dialog(&mut self) {
        let Some(chosen) = self.ui.reports_dialog.as_ref().map(|d| d.chosen) else { return };
        let Some(page) = self.current_page() else { return };
        match self.execute("report.run", &json!({"report": chosen, "page": page, "place": true})) {
            Ok(answer) => match placed(&answer) {
                Some(id) => {
                    self.close_reports_dialog();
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
                    if let Some(dialog) = self.ui.reports_dialog.as_mut() {
                        dialog.message = Some(words);
                    }
                }
            },
            Err(e) => {
                if let Some(dialog) = self.ui.reports_dialog.as_mut() {
                    dialog.message = Some(e.to_string());
                }
            }
        }
    }

    pub(crate) fn reports_dialog(&mut self, ctx: &Context, t: Tokens) {
        let screen = ctx.content_rect();
        let width = (screen.width() - 60.0).clamp(260.0, 460.0);
        let list_h = (screen.height() - 300.0).clamp(88.0, LIST_H);
        let Some(mut dialog) = self.ui.reports_dialog.take() else { return };
        let (mut run, mut close) = (false, false);
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let modal = egui::Modal::new(Id::unique("reports_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.label(RichText::new("Reports").font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(6.0);
            ui.label(RichText::new("Report").font(theme::font(size::LABEL)).color(t.text_dim));
            ui.style_mut().spacing.scroll = egui::style::ScrollStyle::solid();
            let list = egui::ScrollArea::vertical()
                .id_salt("reports_dialog_list")
                .min_scrolled_height(list_h)
                .max_height(list_h)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = 2.0;
                    for report in diacraft_engine::report::REPORTS {
                        let r =
                            ui.selectable_label(dialog.chosen == report.id, RichText::new(report.name).font(theme::font(size::LABEL)).color(t.text));
                        seen.push((format!("reports.item.{}", report.id), r.rect, true));
                        if r.clicked() {
                            dialog.chosen = report.id;
                            dialog.message = None;
                        }
                        if r.double_clicked() {
                            run = true;
                        }
                    }
                });
            seen.push(("reports.list".to_owned(), list.inner_rect, true));
            ui.add_space(6.0);
            if let Some(report) = diacraft_engine::report::find(dialog.chosen) {
                ui.label(RichText::new("Description").font(theme::font(size::LABEL)).color(t.text_dim));
                let said = ui.add(egui::Label::new(RichText::new(report.description).font(theme::font(size::LABEL)).color(t.text)).wrap());
                seen.push(("reports.description".to_owned(), said.rect, true));
                let columns: Vec<&str> = report.columns.iter().map(|c| c.label).collect();
                let listed = ui.add(
                    egui::Label::new(RichText::new(format!("Columns: {}", columns.join(", "))).font(theme::font(size::LABEL)).color(t.text_dim))
                        .wrap(),
                );
                seen.push(("reports.columns".to_owned(), listed.rect, true));
            }
            ui.add_space(4.0);
            if let Some(message) = &dialog.message {
                let said = ui.add(egui::Label::new(RichText::new(message).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
                seen.push(("reports.message".to_owned(), said.rect, true));
                ui.add_space(4.0);
            }
            ui.horizontal(|ui| {
                for (label, key, primary) in [("Run", "reports.run", true), ("Close", "reports.close", false)] {
                    let b = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
                    seen.push((key.to_owned(), b.rect, true));
                    if b.clicked() {
                        if primary { run = true } else { close = true }
                    }
                }
            });
        });
        crate::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if !egui::Popup::is_any_open(ctx) {
            if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
                close = true;
            }
            if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
                run = true;
            }
        }
        self.ui.reports_dialog = Some(dialog);
        if close {
            self.close_reports_dialog();
        } else if run {
            self.run_reports_dialog();
        }
    }
}

/// The table a run placed, from its answer.
fn placed(answer: &Value) -> Option<u32> {
    answer.get("id").and_then(Value::as_u64).and_then(|id| u32::try_from(id).ok())
}
