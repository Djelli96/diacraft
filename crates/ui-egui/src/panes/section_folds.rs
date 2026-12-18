//! The Fill and Line sections of the Format Shape pane's Fill & Line tab, each under a heading that opens and closes it.
//!
//! **Both sections are open at first and stay as the person leaves them while the program runs**: a click on a heading folds or unfolds its section and nothing else, and the
//! options items of the Fill and Line menus (`format.options` with `section` Fill or Line) open the one they stand for and leave the other as it is. A fold is view state of the pane,
//! like its tabs, so a click on a heading sends no command and the drawing does not change. [`heading_row`] is also the heading of the Effects tab's sections.

use egui::{CornerRadius, Response, Sense, Stroke, Ui, pos2, vec2};

use crate::theme::{self, Tokens, size};
use crate::widgets;

/// How tall a heading's row is, in points.
const HEADING_H: f32 = 22.0;

/// A section of the Fill & Line tab, top to bottom.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FillLineSection {
    Fill,
    Line,
}

impl FillLineSection {
    pub(crate) const ALL: [FillLineSection; 2] = [FillLineSection::Fill, FillLineSection::Line];

    /// The name the heading shows and `format.options` takes.
    pub(crate) const fn name(self) -> &'static str {
        match self {
            FillLineSection::Fill => "Fill",
            FillLineSection::Line => "Line",
        }
    }

    /// The section named `name`, in any case.
    pub(crate) fn from_name(name: &str) -> Option<FillLineSection> {
        FillLineSection::ALL.into_iter().find(|s| s.name().eq_ignore_ascii_case(name.trim()))
    }

    /// Its place from the top.
    const fn place(self) -> usize {
        self as usize
    }
}

/// Which sections are open, and the one to bring into view the next time the tab is drawn.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FillLineFolds {
    open: [bool; FillLineSection::ALL.len()],
    pub(crate) reveal: Option<FillLineSection>,
}

impl Default for FillLineFolds {
    fn default() -> Self {
        FillLineFolds { open: [true; FillLineSection::ALL.len()], reveal: None }
    }
}

impl FillLineFolds {
    /// Opens `section` and brings it into view; the other stays as it is.
    pub(crate) fn expand(&mut self, section: FillLineSection) {
        if let Some(open) = self.open.get_mut(section.place()) {
            *open = true;
        }
        self.reveal = Some(section);
    }

    pub(crate) fn toggle(&mut self, section: FillLineSection) {
        if let Some(open) = self.open.get_mut(section.place()) {
            *open = !*open;
        }
    }

    pub(crate) fn is_open(&self, section: FillLineSection) -> bool {
        self.open.get(section.place()).copied().unwrap_or(false)
    }
}

/// A section's heading: a mark that points right while the section is closed and down while it is open, and its name. A press on the row opens or closes the section.
pub(super) fn heading_row(ui: &mut Ui, t: &Tokens, name: &str, open: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), HEADING_H), Sense::click());
    widgets::name_toggle(&resp, true, open, name);
    let painter = ui.painter();
    if resp.hovered() || resp.has_focus() {
        painter.rect_filled(rect, CornerRadius::same(2), t.hover);
    }
    let mark = pos2(rect.left() + 8.0, rect.center().y);
    if open {
        crate::icons::chevron(painter, mark, 3.0, t.text);
    } else {
        let ink = Stroke::new(1.2, t.text);
        painter.line_segment([mark + vec2(-1.5, -3.0), mark + vec2(1.5, 0.0)], ink);
        painter.line_segment([mark + vec2(1.5, 0.0), mark + vec2(-1.5, 3.0)], ink);
    }
    painter.text(pos2(rect.left() + 18.0, rect.center().y), egui::Align2::LEFT_CENTER, name, theme::font(size::TAB), t.text);
    resp
}

#[cfg(test)]
mod tests;
