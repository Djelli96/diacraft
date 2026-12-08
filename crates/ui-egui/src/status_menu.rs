//! The **Customize Status Bar** menu: a right click anywhere on the status bar opens it, and it
//! lists the fifteen items in the order, each ticked while its part of the bar is shown, with the value R15 shows at the right of Page Number,
//! Language, Macro Recording, Permissions and Zoom. A click on an item shows or hides its part (`window.statusBar`), and the menu closes after each
//! click: R15 did not try whether the reference application's stays open, so it does what a menu does.
//!
//! **An item for a part DiaCraft's bar does not have is drawn quiet, with its name, and is not ticked**: Length (DiaCraft shows a 1-D shape's Width and
//! Height), Permissions (DiaCraft has no rights management, so its value is Off), Upload Status (no cloud upload), Pan & Zoom Window (the bar has no
//! button for the pane, which View, Task Panes opens) and Switch Windows (DiaCraft has one drawing window). **View Shortcuts** covers the bar's three view
//! buttons, Presentation Mode and the two that R10 does not name, and **Zoom Slider** the slider with its minus and plus buttons.
//!
//! **The choice is one of the person's settings** (`[interface.status_bar]` of `config.toml`, [`StatusBarPrefs`]), kept through the window's settings
//! store, and never the drawing's: no cell, no undo step and no unsaved mark. A window with no settings keeps it for as long as it runs. Every part is shown
//! on a first run, as the bar was drawn before the menu existed.

use egui::{Align2, Rect, Response, Sense, Stroke, Ui, WidgetInfo, pos2, vec2};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use diacraft_engine::{EngineError, Result};

use crate::app::DiacraftApp;
use crate::status_bar::LANGUAGE;
use crate::theme::{self, Tokens, size};
use crate::widgets::{self, label_colour, paint_button_bg};

/// The title of the menu.
pub const TITLE: &str = "Customize Status Bar";

/// What the Macro Recording item says: DiaCraft records no macros (the owner's ruling).
const NOT_RECORDING: &str = "Not Recording";

/// What the Permissions item says: DiaCraft restricts no drawing.
const PERMISSIONS_OFF: &str = "Off";

/// The height of a row of the menu, and its width.
const ROW: f32 = 24.0;
const MENU_W: f32 = 290.0;

/// The room at a row's left for its check mark.
const MARK: f32 = 28.0;

/// An item of the menu, in the order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StatusItem {
    PageNumber,
    Width,
    Height,
    Length,
    Angle,
    Language,
    MacroRecording,
    Permissions,
    UploadStatus,
    ViewShortcuts,
    Zoom,
    ZoomSlider,
    ZoomToFit,
    PanZoomWindow,
    SwitchWindows,
}

impl StatusItem {
    /// Every item, in the menu's order.
    pub const ALL: [StatusItem; 15] = [
        StatusItem::PageNumber,
        StatusItem::Width,
        StatusItem::Height,
        StatusItem::Length,
        StatusItem::Angle,
        StatusItem::Language,
        StatusItem::MacroRecording,
        StatusItem::Permissions,
        StatusItem::UploadStatus,
        StatusItem::ViewShortcuts,
        StatusItem::Zoom,
        StatusItem::ZoomSlider,
        StatusItem::ZoomToFit,
        StatusItem::PanZoomWindow,
        StatusItem::SwitchWindows,
    ];

    /// The item's key: its name in the settings, in `window.statusBar` and in the window's state.
    pub const fn key(self) -> &'static str {
        match self {
            StatusItem::PageNumber => "page_number",
            StatusItem::Width => "width",
            StatusItem::Height => "height",
            StatusItem::Length => "length",
            StatusItem::Angle => "angle",
            StatusItem::Language => "language",
            StatusItem::MacroRecording => "macro_recording",
            StatusItem::Permissions => "permissions",
            StatusItem::UploadStatus => "upload_status",
            StatusItem::ViewShortcuts => "view_shortcuts",
            StatusItem::Zoom => "zoom",
            StatusItem::ZoomSlider => "zoom_slider",
            StatusItem::ZoomToFit => "zoom_to_fit",
            StatusItem::PanZoomWindow => "pan_zoom_window",
            StatusItem::SwitchWindows => "switch_windows",
        }
    }

    /// The item's name, as the menu shows it.
    pub const fn label(self) -> &'static str {
        match self {
            StatusItem::PageNumber => "Page Number",
            StatusItem::Width => "Width",
            StatusItem::Height => "Height",
            StatusItem::Length => "Length",
            StatusItem::Angle => "Angle",
            StatusItem::Language => "Language",
            StatusItem::MacroRecording => "Macro Recording",
            StatusItem::Permissions => "Permissions",
            StatusItem::UploadStatus => "Upload Status",
            StatusItem::ViewShortcuts => "View Shortcuts",
            StatusItem::Zoom => "Zoom",
            StatusItem::ZoomSlider => "Zoom Slider",
            StatusItem::ZoomToFit => "Zoom to Fit",
            StatusItem::PanZoomWindow => "Pan & Zoom Window",
            StatusItem::SwitchWindows => "Switch Windows",
        }
    }

    /// Whether DiaCraft's status bar has the item's part: an item that has none is quiet in the menu.
    pub const fn built(self) -> bool {
        !matches!(
            self,
            StatusItem::Length | StatusItem::Permissions | StatusItem::UploadStatus | StatusItem::PanZoomWindow | StatusItem::SwitchWindows
        )
    }

    /// The item `name` names, by its key or by its name as the menu shows it, in any case of letters.
    pub fn find(name: &str) -> Option<StatusItem> {
        StatusItem::ALL.into_iter().find(|item| item.key().eq_ignore_ascii_case(name) || item.label().eq_ignore_ascii_case(name))
    }

    /// Why the bar cannot show the item's part, for an item it has none for.
    fn missing(self) -> String {
        let why = match self {
            StatusItem::Length => "it shows the Width and Height of a 1-D shape",
            StatusItem::Permissions => "DiaCraft restricts no drawing",
            StatusItem::UploadStatus => "DiaCraft uploads nothing",
            StatusItem::PanZoomWindow => "View, Task Panes opens the Pan & Zoom window",
            _ => "DiaCraft has one drawing window",
        };
        format!("the status bar has no {} part: {why}", self.label())
    }
}

/// `[interface.status_bar]`: which parts of the status bar are shown, one key for each item the bar has a part for. A key a file does not have reads
/// shown, so a first run shows the whole bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct StatusBarPrefs {
    pub page_number: bool,
    pub width: bool,
    pub height: bool,
    pub angle: bool,
    pub language: bool,
    pub macro_recording: bool,
    pub view_shortcuts: bool,
    pub zoom: bool,
    pub zoom_slider: bool,
    pub zoom_to_fit: bool,
}

impl Default for StatusBarPrefs {
    fn default() -> StatusBarPrefs {
        StatusBarPrefs {
            page_number: true,
            width: true,
            height: true,
            angle: true,
            language: true,
            macro_recording: true,
            view_shortcuts: true,
            zoom: true,
            zoom_slider: true,
            zoom_to_fit: true,
        }
    }
}

impl StatusBarPrefs {
    /// The setting of `item`, or `None` for an item the bar has no part for.
    fn slot(&mut self, item: StatusItem) -> Option<&mut bool> {
        Some(match item {
            StatusItem::PageNumber => &mut self.page_number,
            StatusItem::Width => &mut self.width,
            StatusItem::Height => &mut self.height,
            StatusItem::Angle => &mut self.angle,
            StatusItem::Language => &mut self.language,
            StatusItem::MacroRecording => &mut self.macro_recording,
            StatusItem::ViewShortcuts => &mut self.view_shortcuts,
            StatusItem::Zoom => &mut self.zoom,
            StatusItem::ZoomSlider => &mut self.zoom_slider,
            StatusItem::ZoomToFit => &mut self.zoom_to_fit,
            StatusItem::Length | StatusItem::Permissions | StatusItem::UploadStatus | StatusItem::PanZoomWindow | StatusItem::SwitchWindows => {
                return None;
            }
        })
    }

    /// Whether the part of `item` is shown: never for an item the bar has no part for.
    pub fn shown(mut self, item: StatusItem) -> bool {
        self.slot(item).is_some_and(|on| *on)
    }

    /// Shows or hides the part of `item`. → `false`, and nothing changed, for an item the bar has no part for.
    pub fn set(&mut self, item: StatusItem, on: bool) -> bool {
        match self.slot(item) {
            Some(slot) => {
                *slot = on;
                true
            }
            None => false,
        }
    }

    /// The size the bar gives of the one selected shape, `summary` ("Width: …   Height: …   Angle: …"), with only the fields whose items are ticked,
    /// in their order; `None` when none is left. A field that is no item of the menu (the place of a guide selected) is always kept.
    pub fn size_fields(self, summary: &str) -> Option<String> {
        let kept: Vec<&str> = summary
            .split(SIZE_GAP)
            .filter(|field| {
                let field = field.trim_start();
                [("Width:", StatusItem::Width), ("Height:", StatusItem::Height), ("Angle:", StatusItem::Angle)]
                    .into_iter()
                    .find(|(head, _)| field.starts_with(head))
                    .is_none_or(|(_, item)| self.shown(item))
            })
            .filter(|field| !field.trim().is_empty())
            .collect();
        (!kept.is_empty()).then(|| kept.join(SIZE_GAP))
    }
}

/// The room between the fields of a shape's size on the bar (`edit::selection_summary`).
const SIZE_GAP: &str = "   ";

impl DiacraftApp {
    /// Which parts of the status bar are shown: the person's settings, or the window's own when it has none.
    pub(crate) fn status_bar_prefs(&self) -> StatusBarPrefs {
        self.prefs().map_or(self.ui.status_bar, |profile| profile.get().interface.status_bar)
    }

    /// Shows the part of `item`, or hides it, or with no `on` turns it: one of the person's settings, saved shortly after and when the window closes, and
    /// nothing of the drawing (`window.statusBar`). An item the bar has no part for is refused.
    pub(crate) fn turn_status_item(&mut self, item: StatusItem, on: Option<bool>) -> Result<()> {
        if !item.built() {
            return Err(EngineError::Disabled { cmd: "window.statusBar".to_owned(), reason: item.missing() });
        }
        let on = on.unwrap_or(!self.status_bar_prefs().shown(item));
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| {
                    prefs.interface.status_bar.set(item, on);
                });
            }
            None => {
                self.ui.status_bar.set(item, on);
            }
        }
        Ok(())
    }

    /// Which page of how many the drawing area shows, counting from 1 in the order of the tabs, without choosing the page as [`DiacraftApp::page_position`] does.
    fn page_of_pages(&self) -> Option<(usize, usize)> {
        let doc = self.session().document()?;
        let order = crate::page_tabs::tab_order(doc);
        let current = self.ui.page.filter(|p| doc.page(*p).is_some()).or_else(|| order.first().map(|(id, _)| *id))?;
        let n = order.iter().position(|(id, _)| *id == current).map_or(1, |i| i.saturating_add(1));
        Some((n, order.len()))
    }

    /// The value the menu shows at the right of `item`: the page number, the language, the recorder, the permissions and the zoom.
    pub(crate) fn status_value(&self, item: StatusItem) -> Option<String> {
        match item {
            StatusItem::PageNumber => self.page_of_pages().map(|(n, of)| format!("{n} of {of}")),
            StatusItem::Language => Some(LANGUAGE.to_owned()),
            StatusItem::MacroRecording => Some(NOT_RECORDING.to_owned()),
            StatusItem::Permissions => Some(PERMISSIONS_OFF.to_owned()),
            StatusItem::Zoom => Some(format!("{:.0}%", self.zoom() * 100.0)),
            _ => None,
        }
    }

    /// What the window's state says of the bar (`statusBar`): the menu's items in order, each with its key, its name, whether its part is shown,
    /// whether the bar has one, and its value.
    pub(crate) fn status_bar_state(&self) -> Value {
        let prefs = self.status_bar_prefs();
        let items: Vec<Value> = StatusItem::ALL
            .into_iter()
            .map(|item| {
                json!({
                    "item": item.key(),
                    "label": item.label(),
                    "shown": prefs.shown(item),
                    "available": item.built(),
                    "value": self.status_value(item),
                })
            })
            .collect();
        Value::Array(items)
    }

    /// The Customize Status Bar menu: opened by a right click anywhere on `bar` (the status bar's place, under no other layer), and drawn at the pointer,
    /// upward where it fits. An item chosen runs `window.statusBar`, and the menu closes.
    pub(crate) fn status_menu(&mut self, ui: &Ui, t: &Tokens, bar: Rect) {
        let ctx = ui.ctx().clone();
        let id = egui::Id::unique("status_bar.customize");
        let pressed = ui.input(|i| i.pointer.secondary_clicked()) && ctx.rect_contains_pointer(ui.layer_id(), bar);
        let mut chosen: Option<(StatusItem, bool)> = None;
        egui::Popup::new(id, ctx, egui::PopupAnchor::PointerFixed, ui.layer_id())
            .kind(egui::PopupKind::Menu)
            .layout(egui::Layout::top_down_justified(egui::Align::Min))
            .style(egui::containers::menu::menu_style)
            .align(egui::RectAlign::TOP_START)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClick)
            .accessible_name(TITLE)
            .open_memory(pressed.then_some(egui::SetOpenCommand::Bool(true)))
            .show(|ui| {
                // As wide as its rows, and as tall as the window lets a menu be: a short window scrolls it (`menu_scroll`).
                let width = MENU_W.min((ui.ctx().content_rect().width() - 16.0).max(160.0));
                widgets::menu_scroll::tall_menu(ui, t, width, |ui| {
                    self.status_menu_title(ui, t);
                    let prefs = self.status_bar_prefs();
                    for item in StatusItem::ALL {
                        let on = prefs.shown(item);
                        if self.status_menu_row(ui, t, item, on).clicked() && item.built() {
                            chosen = Some((item, on));
                        }
                    }
                });
            });
        if let Some((item, on)) = chosen
            && let Err(e) = self.execute("window.statusBar", &json!({ "item": item.key(), "shown": !on }))
        {
            self.set_notice(&e.to_string());
        }
    }

    /// The menu's title, over its items.
    fn status_menu_title(&mut self, ui: &mut Ui, t: &Tokens) {
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
        resp.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, TITLE));
        ui.painter().text(pos2(rect.left() + 8.0, rect.center().y), Align2::LEFT_CENTER, TITLE, theme::font(size::LABEL), t.text_dim);
        ui.painter().hline(rect.left() + 6.0..=rect.right() - 6.0, rect.bottom() - 1.0, Stroke::new(1.0, t.separator));
        self.note("status.menu.title", rect, false);
    }

    /// A row of the menu: a check mark while the part of `item` is shown (`on`), its name, and its value at the right. A row for a part the bar does not have
    /// is quiet, and its tip says why.
    fn status_menu_row(&mut self, ui: &mut Ui, t: &Tokens, item: StatusItem, on: bool) -> Response {
        let enabled = item.built();
        let value = self.status_value(item);
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), if enabled { Sense::click() } else { Sense::hover() });
        resp.widget_info(|| {
            let mut info = WidgetInfo::selected(egui::Role::CheckBox, enabled, on, item.label());
            info.current_text_value.clone_from(&value);
            info
        });
        paint_button_bg(ui, rect, &resp, enabled, false, t, 3);
        let painter = ui.painter();
        if on {
            let c = pos2(rect.left() + MARK / 2.0, rect.center().y);
            painter.line_segment([c + vec2(-4.0, 0.0), c + vec2(-1.0, 3.0)], Stroke::new(1.5, t.accent));
            painter.line_segment([c + vec2(-1.0, 3.0), c + vec2(5.0, -4.0)], Stroke::new(1.5, t.accent));
        }
        let font = theme::font(size::LABEL);
        let ink = label_colour(t, enabled);
        let name_w = widgets::text_width(ui, item.label(), &font);
        painter.text(pos2(rect.left() + MARK, rect.center().y), Align2::LEFT_CENTER, item.label(), font.clone(), ink);
        if let Some(value) = &value {
            // The value takes the room right of the name, and gives up its start before it would run over the name.
            let room = rect.right() - 10.0 - (rect.left() + MARK + name_w + 16.0);
            let shown = crate::status_bar::elided(ui, value, &font, if enabled { t.text_dim } else { t.text_disabled }, room);
            let at = pos2(rect.right() - 10.0 - shown.size().x, rect.center().y - shown.size().y * 0.5);
            ui.painter().galley(at, shown, t.text_dim);
        }
        self.note(format!("status.menu.{}", item.key()), rect, enabled);
        if enabled { resp } else { resp.on_hover_text(widgets::tip(item.label(), false)) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_items_are_r15s_fifteen_with_unique_keys_and_names() {
        assert_eq!(StatusItem::ALL.len(), 15);
        for (i, a) in StatusItem::ALL.iter().enumerate() {
            for b in StatusItem::ALL.iter().skip(i + 1) {
                assert_ne!(a.key(), b.key());
                assert_ne!(a.label(), b.label());
            }
            assert_eq!(StatusItem::find(a.key()), Some(*a));
            assert_eq!(StatusItem::find(a.label()), Some(*a));
            assert_eq!(StatusItem::find(&a.label().to_uppercase()), Some(*a));
        }
        assert_eq!(StatusItem::find(""), None);
        assert_eq!(StatusItem::find("ruler"), None);
        assert_eq!(StatusItem::ALL.iter().filter(|i| !i.built()).count(), 5);
    }

    #[test]
    fn every_part_is_shown_at_first_and_set_reaches_only_parts_the_bar_has() {
        let mut prefs = StatusBarPrefs::default();
        for item in StatusItem::ALL {
            assert_eq!(prefs.shown(item), item.built(), "{item:?}");
            assert_eq!(prefs.set(item, false), item.built(), "{item:?}");
            assert!(!prefs.shown(item), "{item:?}");
        }
        assert_eq!(prefs, with_all(false));
        assert_eq!(with_all(true), StatusBarPrefs::default());
    }

    /// Settings with every part the bar has shown, or every one hidden.
    fn with_all(on: bool) -> StatusBarPrefs {
        let mut prefs = StatusBarPrefs::default();
        for item in StatusItem::ALL {
            prefs.set(item, on);
        }
        prefs
    }

    #[test]
    fn the_size_keeps_the_fields_that_are_ticked() {
        let summary = "Width: 1.5 in.   Height: 1 in.   Angle: 0\u{b0}";
        let all = StatusBarPrefs::default();
        assert_eq!(all.size_fields(summary).as_deref(), Some(summary));
        let mut prefs = all;
        prefs.set(StatusItem::Height, false);
        assert_eq!(prefs.size_fields(summary).as_deref(), Some("Width: 1.5 in.   Angle: 0\u{b0}"));
        prefs.set(StatusItem::Width, false);
        assert_eq!(prefs.size_fields(summary).as_deref(), Some("Angle: 0\u{b0}"));
        prefs.set(StatusItem::Angle, false);
        assert_eq!(prefs.size_fields(summary), None);
        assert_eq!(prefs.size_fields("Vertical guide at 4 in").as_deref(), Some("Vertical guide at 4 in"), "a guide's place is no item");
        assert_eq!(all.size_fields(""), None);
    }

    #[test]
    fn a_file_with_no_keys_reads_every_part_shown_and_one_key_reads_alone() {
        let read: StatusBarPrefs = serde_json::from_value(json!({})).unwrap_or_else(|_| with_all(false));
        assert_eq!(read, StatusBarPrefs::default());
        let read: StatusBarPrefs = serde_json::from_value(json!({"language": false})).unwrap_or_default();
        assert!(!read.shown(StatusItem::Language));
        assert!(read.shown(StatusItem::Zoom));
    }
}
