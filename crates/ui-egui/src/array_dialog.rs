//! Array Shapes in the window: the dialog of Home › Arrange › Position › Array Shapes... and of View › Macros › Add-Ons › Extras.
//!
//! The window is thin: it reads the fields, turns the drawing's lengths into paper inches, sends one `shape.array` for the shapes selected on the page on view, and selects what the answer
//! names, the copies. It holds no rule of the grid: the engine decides what is refused, and its words stay in the dialog.
//!
//! The two groups stand side by side, Rows and Columns, each with a Spacing and a Number; then what a spacing measures and the box Match primary shape's rotation. **It opens the same every
//! time**: Between shape centers, 2 rows 0.5 in apart and 3 columns 1 in apart (10 mm and 25 mm on a metric page), the box clear. Nothing is kept for the next time. **Apply** makes the
//! array with the dialog still open. **OK** after an Apply with nothing changed only closes; after a change it makes another. **Cancel** closes and takes nothing back (Undo does).

use diacraft_engine::draw::ruler_grid::ruler_grid;
use diacraft_engine::draw::units_per_inch;
use diacraft_engine::stencil::Units;
use diacraft_i18n::tl;
use diacraft_units::Unit;
use egui::{Context, Id, Key, Modifiers, Rect, RichText, Ui, vec2};
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::measure::{length_text, parse_length};
use crate::theme::{self, Tokens, size};
use crate::widgets;

/// How many rows and how many columns the dialog opens with.
const START_ROWS: &str = "2";
const START_COLUMNS: &str = "3";

/// The spacing the rows open with, in drawing inches: half an inch, or 10 mm on a metric page.
const START_ROW_SPACING_US: f64 = 0.5;
const START_ROW_SPACING_METRIC: f64 = 10.0 / 25.4;

/// The spacing the columns open with, in drawing inches: an inch, or 25 mm on a metric page.
const START_COLUMN_SPACING_US: f64 = 1.0;
const START_COLUMN_SPACING_METRIC: f64 = 25.0 / 25.4;

/// The most characters a field takes: a length with its unit, or a short sum.
const FIELD_CHARS: usize = 32;

/// How wide a field is, in points.
const FIELD_W: f32 = 90.0;

/// What the fields hold.
#[derive(Clone, Debug, PartialEq)]
struct Draft {
    rows: String,
    columns: String,
    row_spacing: String,
    column_spacing: String,
    /// Between shape edges, else between shape centers.
    edges: bool,
    match_rotation: bool,
}

impl Draft {
    /// What the dialog opens with, the spacings in `unit` (`metric`: on a metric page).
    fn starting(unit: Unit, metric: bool) -> Self {
        let spacing = |us: f64, metric_value: f64| length_text(if metric { metric_value } else { us }, unit);
        Self {
            rows: START_ROWS.to_owned(),
            columns: START_COLUMNS.to_owned(),
            row_spacing: spacing(START_ROW_SPACING_US, START_ROW_SPACING_METRIC),
            column_spacing: spacing(START_COLUMN_SPACING_US, START_COLUMN_SPACING_METRIC),
            edges: false,
            match_rotation: false,
        }
    }
}

/// The dialog while it is open.
pub struct ArrayDialog {
    /// The page the shapes were selected on when it opened.
    page: u32,
    /// The unit the page's lengths are typed and shown in.
    unit: Unit,
    /// Drawing inches to a paper inch: the command takes paper inches.
    k: f64,
    draft: Draft,
    /// What Apply made last, so that OK after it with nothing changed only closes.
    applied: Option<Draft>,
    error: Option<String>,
}

/// A whole number of places typed in a field, or the words that refuse it.
fn places(text: &str, field: &str) -> Result<u32, String> {
    text.trim().parse().map_err(|_| format!("{field}: {}", tl!("give a whole number.")))
}

impl ArrayDialog {
    /// The parameters of `shape.array` for the shapes `ids`, with the spacings in paper inches, or the words that refuse a field.
    fn params(&self, ids: &[u32]) -> Result<Value, String> {
        let k = if self.k.is_finite() && self.k > 0.0 { self.k } else { 1.0 };
        let d = &self.draft;
        let spacing = |text: &str, field: &str| parse_length(text, self.unit).map(|inches| inches / k).map_err(|words| format!("{field}: {words}"));
        Ok(json!({
            "ids": ids,
            "rows": places(&d.rows, tl!("Rows, Number"))?,
            "row_spacing": spacing(&d.row_spacing, tl!("Rows, Spacing"))?,
            "columns": places(&d.columns, tl!("Columns, Number"))?,
            "column_spacing": spacing(&d.column_spacing, tl!("Columns, Spacing"))?,
            "between": if d.edges { "edges" } else { "centers" },
            "match_rotation": d.match_rotation,
            "page": self.page,
        }))
    }

    /// Whether the fields hold what Apply made last.
    fn made(&self) -> bool {
        self.applied.as_ref() == Some(&self.draft)
    }
}

impl DiacraftApp {
    /// What the Array Shapes dialog holds (`None`: it is closed). For the window state, tests and agents.
    pub fn array_dialog_state(&self) -> Option<Value> {
        self.ui.array.as_ref().map(|d| {
            json!({
                "page": d.page,
                "rows": d.draft.rows,
                "row_spacing": d.draft.row_spacing,
                "columns": d.draft.columns,
                "column_spacing": d.draft.column_spacing,
                "between": if d.draft.edges { "edges" } else { "centers" },
                "match_rotation": d.draft.match_rotation,
                "applied": d.applied.is_some(),
                "error": d.error,
            })
        })
    }

    /// Opens the dialog on the shapes selected; one that is open stays as it is.
    pub(crate) fn open_array_dialog(&mut self) -> diacraft_engine::Result<()> {
        if self.ui.array.is_some() {
            return Ok(());
        }
        let (page, _) = self.selection_target("arrange.array_shapes")?;
        let Some(doc) = self.session().document() else { return Ok(()) };
        let unit = ruler_grid(doc, page).map_or(Unit::Inch, |fields| fields.unit);
        let k = units_per_inch(doc, page);
        let metric = Units::of_page(doc, page) == Units::Metric;
        self.ui.array = Some(ArrayDialog { page, unit, k, draft: Draft::starting(unit, metric), applied: None, error: None });
        Ok(())
    }

    pub(crate) fn close_array_dialog(&mut self) {
        self.ui.array = None;
    }

    /// Sends one `shape.array` of the selection with what the fields hold, and selects the copies → whether it was made. A refusal stays in the dialog, which stays.
    fn send_array(&mut self) -> bool {
        let ids = self.selection_target("arrange.array_shapes").map(|(_, ids)| ids).map_err(|e| crate::shape_data::words(&e));
        let Some(d) = self.ui.array.as_ref() else { return false };
        let (page, sent) = (d.page, ids.and_then(|ids| d.params(&ids)));
        let answer = sent.and_then(|params| {
            self.commit_pending_text();
            self.execute("shape.array", &params).map_err(|e| crate::shape_data::words(&e))
        });
        match answer {
            Ok(answer) => {
                let selected = crate::clipboard::ids_of(&answer, "selected");
                self.select(&selected);
                self.keep_preview(page, &selected);
                if let Some(d) = self.ui.array.as_mut() {
                    d.applied = Some(d.draft.clone());
                    d.error = None;
                }
                true
            }
            Err(words) => {
                if let Some(d) = self.ui.array.as_mut() {
                    d.error = Some(words);
                }
                false
            }
        }
    }

    /// OK: closes after an Apply of the same fields; else makes the array and closes if it was made.
    fn ok_array_dialog(&mut self) {
        let made = self.ui.array.as_ref().is_some_and(ArrayDialog::made);
        if made || self.send_array() {
            self.close_array_dialog();
        }
    }

    pub(crate) fn array_dialogs(&mut self, ctx: &Context, t: Tokens) {
        if self.ui.array.is_none() {
            return;
        }
        // Enter is OK, but not while a box has the keyboard: there Enter ends the typing.
        let typing = ctx.text_edit_focused();
        let Some(mut d) = self.ui.array.take() else { return };
        let mut pressed = Pressed::default();
        let mut seen: Vec<(String, Rect, bool)> = Vec::new();
        let modal = egui::Modal::new(Id::unique("array_shapes_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(400.0);
            ui.label(RichText::new(tl!("Array Shapes")).font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(6.0);
            ui.label(RichText::new(tl!("Repeat the shapes selected in rows and columns.")).font(theme::font(size::LABEL)).color(t.text_dim));
            ui.add_space(6.0);
            ui.columns(2, |columns| {
                axis(&mut columns[0], &t, tl!("Rows"), "row", &mut d.draft.row_spacing, &mut d.draft.rows, &mut seen);
                axis(&mut columns[1], &t, tl!("Columns"), "column", &mut d.draft.column_spacing, &mut d.draft.columns, &mut seen);
            });
            ui.add_space(8.0);
            ui.label(RichText::new(tl!("Spacing")).font(theme::font(size::LABEL)).strong().color(t.text_dim));
            for (edges, key, words) in [(false, "array.centers", tl!("Between shape centers")), (true, "array.edges", tl!("Between shape edges"))] {
                let radio = ui.radio(d.draft.edges == edges, RichText::new(words).font(theme::font(size::LABEL)).color(t.text));
                seen.push((key.to_owned(), radio.rect, true));
                if radio.clicked() {
                    d.draft.edges = edges;
                    d.error = None;
                }
            }
            ui.add_space(4.0);
            let words = RichText::new(tl!("Match primary shape's rotation")).font(theme::font(size::LABEL)).color(t.text);
            let turned = ui.checkbox(&mut d.draft.match_rotation, words);
            seen.push(("array.rotation".to_owned(), turned.rect, true));
            ui.add_space(8.0);
            if let Some(error) = &d.error {
                let said = ui.add(egui::Label::new(RichText::new(error).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
                seen.push(("array.error".to_owned(), said.rect, true));
                ui.add_space(4.0);
            }
            buttons(ui, &mut pressed, &mut seen);
        });
        crate::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if !egui::Popup::is_any_open(ctx) {
            if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
                pressed.cancel = true;
            }
            if !typing && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
                pressed.ok = true;
            }
        }
        self.ui.array = Some(d);
        if pressed.cancel {
            self.close_array_dialog();
        } else if pressed.ok {
            self.ok_array_dialog();
        } else if pressed.apply {
            self.send_array();
        }
    }
}

/// Which of the buttons was pressed in a frame.
#[derive(Default)]
struct Pressed {
    apply: bool,
    ok: bool,
    cancel: bool,
}

/// The row at the foot of the dialog: Help, Apply, OK and Cancel. The buttons are known by `array.apply`, `array.ok` and `array.cancel`.
fn buttons(ui: &mut Ui, pressed: &mut Pressed, seen: &mut Vec<(String, Rect, bool)>) {
    ui.horizontal(|ui| {
        widgets::dialog_help(ui, "array_shapes", None);
        for (label, key, action) in [
            (tl!("Apply"), "array.apply", &mut pressed.apply),
            (tl!("OK"), "array.ok", &mut pressed.ok),
            (tl!("Cancel"), "array.cancel", &mut pressed.cancel),
        ] {
            let b = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
            seen.push((key.to_owned(), b.rect, true));
            *action = b.clicked();
        }
    });
}

/// One group of the dialog, Rows or Columns: its heading, its Spacing and its Number. The boxes are known by `array.<axis>_spacing` and `array.<axis>s`.
fn axis(ui: &mut Ui, t: &Tokens, title: &str, axis: &str, spacing: &mut String, number: &mut String, seen: &mut Vec<(String, Rect, bool)>) {
    ui.label(RichText::new(title).font(theme::font(size::LABEL)).strong().color(t.text_dim));
    // i18n: The captions of two boxes of the Array Shapes dialog: the distance from one row or column to the next, and how many there are.
    for (caption, key, text) in [(tl!("Spacing"), format!("array.{axis}_spacing"), spacing), (tl!("Number"), format!("array.{axis}s"), number)] {
        ui.horizontal(|ui| {
            ui.label(RichText::new(caption).font(theme::font(size::LABEL)).color(t.text));
            let edit =
                ui.add(egui::TextEdit::singleline(text).id_salt(&key).desired_width(FIELD_W).char_limit(FIELD_CHARS).font(theme::font(size::LABEL)));
            let words = format!("{title}, {caption}");
            edit.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, &words));
            seen.push((key, edit.rect, true));
        });
    }
}

#[cfg(test)]
mod tests;
