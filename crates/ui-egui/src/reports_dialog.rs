//! **What it is.** DiaCraft's own dialog over its ten report definitions (`report.list`): a list of the reports by name, the description of the
//! one chosen and its columns, and **Run** and **Close**. It opens on the first, Inventory, and shows the ten names without a scroll bar
//! where the window is tall enough. **Run opens the Run Report step** (`reports_run.rs`): Table on the page, or a
//! CSV file. With Table on the page OK calls `report.run` with `place: true` on the page on view, so the table lands at the page's centre as one undo
//! step, is selected, and the dialog closes with a notice of what was placed; with CSV file it calls `report.export`. A report that matches nothing says so
//! in the step, which stays open and changes nothing. Close and Escape change nothing (Escape leaves the step first); Enter is Run, and OK in the step.
//!
//! **What it is not.** The reference's dialog also has New, Modify, Remove and Browse for definitions, a choice of the drawing's own reports, and a second
//! dialog that writes the report to a workbook, a web page, an XML file or a shape that holds a workbook. DiaCraft has none of these: its reports are
//! the ten it ships, the table is its own figure, and the one file it writes is CSV. The help topic says so.

use egui::{Context, Id, Key, Modifiers, RichText, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::theme::{self, Tokens, size};

/// The Reports dialog while it is open.
pub struct ReportsDialog {
    pub(crate) step: Option<crate::reports_run::RunStep>,
}
    pub fn reports_dialog_choice(&self) -> Option<&'static str> {
    pub fn reports_dialog_message(&self) -> Option<&str> {
    pub fn reports_dialog_run(&self) -> Value {
        self.ui.reports_dialog.as_ref().and_then(|d| d.step.as_ref()).map_or(Value::Null, crate::reports_run::RunStep::state)
        let step = crate::reports_run::RunStep::new(&self.ui.report_run, self.default_report_path(name));
        let (mut run, mut close) = (false, false);
        let mut asked = crate::reports_run::StepAsked::default();
            if let Some(step) = dialog.step.as_mut() {
                asked = crate::reports_run::draw_step(ui, &t, step, can_browse, &mut seen);
                return;
            }
            let list = egui::ScrollArea::vertical()
                .id_salt("reports_dialog_list")
                .min_scrolled_height(list_h)
                .max_height(list_h)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                        let r =
                            ui.selectable_label(dialog.chosen == report.id, RichText::new(report.name).font(theme::font(size::LABEL)).color(t.text));
                });
                let listed = ui.add(
                    egui::Label::new(RichText::new(format!("Columns: {}", columns.join(", "))).font(theme::font(size::LABEL)).color(t.text_dim))
                        .wrap(),
                );
            ui.horizontal(|ui| {
                crate::widgets::dialog_help(ui, "reports", None);
                        if primary { run = true } else { close = true }
                    }
                }
            });
        });
        crate::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
                if in_step { asked.cancel = true } else { close = true }
            }
            if !typing && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
                if in_step { asked.ok = true } else { run = true }
            }
        }
        if close {
            self.close_reports_dialog();
        } else if run {
