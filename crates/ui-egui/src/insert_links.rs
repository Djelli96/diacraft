//! Insert, Links, Link: the Hyperlinks dialog and following a link.
//!
//! **The dialog** (the image): the shape's hyperlinks in a list, the boxes **Address**, **Sub-address** and **Description** of the one chosen, the buttons **New**, **Delete** and **Default**, and
//! **OK** and **Cancel**. It is opened with Ctrl+K or Insert, Links, Link, for the shapes selected (Link is greyed out with none). It works on a draft, as the other dialogs do: nothing is sent
//! until OK, and then, for **one shape**, **one `hyperlink.set`** (one undo step, "Insert Hyperlinks") with the whole list: a row kept by its name, a row made here with none, and a row left out is taken away.
//!
//! **Several shapes** (census F379; the brief's provisional rule while is open): the dialog opens on one new row, whatever
//! links the shapes hold, and OK sends **one `hyperlink.add`** with the rows typed (one undo step, "Insert Hyperlinks"): every shape keeps its links and gains these after them. A shape on a
//! locked layer is passed over, and one notice says how many were (the window keeps such a shape out of a selection, so this is a layer locked while the dialog was open).
//! A link with neither an address nor a sub-address is no link and is left out (the engine would refuse it). A **Page** list beside the sub-address fills it with a page's name (the dialog's
//! Browse for a page). **Not in this dialog** (ours, recorded): the "Use relative path for hyperlink" box (a link to a file is not followed from a click, so there is no path to make relative),
//! and the Browse button of the address (the address is a web, FTP or mail address, or empty for this drawing), leave their behaviour open. A refusal of the engine is
//! said in the dialog, which stays open.
//!
//! **Following a link**: a **Ctrl+click** on a shape that holds links, with **no shape selected** (with another shape selected the click only adds to the selection), follows the one marked
//! default, else the first that is not hidden. A link of this drawing goes to its page (and selects its shape); a web, FTP or mail address is handed to the system (`link_open.rs`), which the
//! window does on its next frame, **for a person's click only**: a click the control channel sends opens nothing and says so. Only those are followed: `hyperlink.follow` refuses a file or
//! another program in words and the refusal is the notice. The window command is `window.followLink {id}`, which answers an address and opens it only when the program was
//! started with `--automation-open-links`.

use diacraft_engine::{EngineError, Result, undo_label};
use egui::{Context, CornerRadius, Id, Key, Modifiers, RichText, Sense, Stroke, StrokeKind, TextEdit, Ui, vec2};
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::theme::{self, Tokens, size};

/// The height of a row of a list, in points.
pub(crate) const ROW_H: f32 = 24.0;

/// The most characters each box takes (the engine's own cap).
const MAX_CHARS: usize = 4_096;

/// One link of the draft: a row of the shape as it was (`name`), or one made in the dialog.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Row {
    pub name: Option<String>,
    pub description: String,
    pub address: String,
    pub sub_address: String,
    pub default: bool,
}

impl Row {
    fn made() -> Row {
        Row { name: None, description: String::new(), address: String::new(), sub_address: String::new(), default: false }
    }

    /// What the list says of the row: its description, else where it goes, else its place in the list from 1 (`Hyperlink1`).
    fn caption(&self, place: usize) -> String {
        let words = [&self.description, &self.address, &self.sub_address].into_iter().find(|t| !t.trim().is_empty());
        let mut text =
            words.map_or_else(|| place.checked_add(1).map_or_else(|| "Hyperlink".to_owned(), |n| format!("Hyperlink{n}")), |t| t.trim().to_owned());
        if self.default {
            text.push_str("  (default)");
        }
        text
    }

    /// Whether the row says where it goes: a link with neither an address nor a sub-address is no link.
    fn goes_somewhere(&self) -> bool {
        !self.address.trim().is_empty() || !self.sub_address.trim().is_empty()
    }
}

/// The Hyperlinks dialog while it is open.
#[derive(Clone, Debug)]
pub struct LinksDialog {
    page: u32,
    /// The shapes it is for, in the order they were selected: one, whose list the draft is, or several, which the draft's rows are added to.
    ids: Vec<u32>,
    rows: Vec<Row>,
    /// The row the boxes show.
    selected: usize,
    /// What the engine refused the last OK with, said in the dialog.
    error: Option<String>,
    /// The names of the pages, for the Page list.
    pages: Vec<String>,
}

impl LinksDialog {
    /// Whether the dialog adds its rows to several shapes (`hyperlink.add`) rather than setting one shape's list.
    fn adding(&self) -> bool {
        self.ids.len() > 1
    }

    /// The `links` of the `hyperlink.set` or `hyperlink.add` OK sends: each row that goes somewhere, kept rows by name.
    fn links(&self) -> Vec<Value> {
        self.rows
            .iter()
            .filter(|r| r.goes_somewhere())
            .map(|r| {
                let mut map = Map::new();
                if let Some(name) = &r.name {
                    map.insert("name".to_owned(), json!(name));
                }
                map.insert("description".to_owned(), json!(r.description.trim()));
                map.insert("address".to_owned(), json!(r.address.trim()));
                map.insert("sub_address".to_owned(), json!(r.sub_address.trim()));
                map.insert("default".to_owned(), json!(r.default));
                Value::Object(map)
            })
            .collect()
    }
}

/// What a press in the dialog chose, taken after the card is drawn.
#[derive(Default)]
struct Pressed {
    ok: bool,
    cancel: bool,
    new: bool,
    delete: bool,
    default: bool,
}

fn bad(cmd: &str, msg: impl Into<String>) -> EngineError {
    EngineError::BadParams { cmd: cmd.to_owned(), msg: msg.into() }
}

impl DiacraftApp {
    /// The dialog's state for the window state and the tests: `null` when it is closed, else the shape, the rows and the one chosen.
    pub(crate) fn links_state(&self) -> Value {
        let Some(d) = &self.ui.insert.links else { return Value::Null };
        json!({
            "id": d.ids.first(),
            "ids": d.ids,
            "adding": d.adding(),
            "page": d.page,
            "selected": d.selected,
            "error": d.error,
            "rows": d.rows.iter().map(|r| json!({
                "name": r.name,
                "description": r.description,
                "address": r.address,
                "sub_address": r.sub_address,
                "default": r.default,
            })).collect::<Vec<_>>(),
        })
    }

    /// The one shape selected, with the page it is on: what Field, Symbol and Define Shape Data work on.
    pub(crate) fn one_shape_selected(&self) -> Option<(u32, u32)> {
        match self.shapes_selected()? {
            (page, ids) if ids.len() == 1 => ids.first().map(|id| (page, *id)),
            _ => None,
        }
    }

    /// The shapes selected, one or more, with the page they are on: what Link works on.
    pub(crate) fn shapes_selected(&self) -> Option<(u32, Vec<u32>)> {
        let doc = self.session().document()?;
        let chosen = self.ui.page.filter(|p| doc.page(*p).is_some());
        let page = chosen.or_else(|| crate::page_tabs::tab_order(doc).first().map(|(id, _)| *id))?;
        let ids = self.ui.edit.selection();
        (!ids.is_empty()).then(|| (page, ids.to_vec()))
    }

    /// Whether Link can run now, and if not why: one shape or more selected (several).
    pub(crate) fn links_enabled(&self) -> std::result::Result<(), String> {
        self.command_enabled("hyperlink.set")?;
        match self.shapes_selected() {
            None => Err("select one shape or more to give them a hyperlink".to_owned()),
            Some((_, ids)) if ids.len() > 1 => self.command_enabled("hyperlink.add"),
            Some(_) => Ok(()),
        }
    }

    /// Opens the dialog for the shapes selected: for one, its links are asked of the engine (`hyperlink.list`); for several, the dialog starts on one new row.
    /// An open dialog stays as it is.
    pub(crate) fn open_links(&mut self) -> Result<()> {
        const ID: &str = "window.hyperlinks";
        if self.ui.insert.links.is_some() {
            return Ok(());
        }
        let (page, ids) = self.shapes_selected().ok_or_else(|| bad(ID, "select one shape or more to give them a hyperlink"))?;
        // A text box that is open ends first: what was typed is kept.
        self.commit_pending_text();
        // The pages to link to, in the order they are numbered, as the tabs show them.
        let pages = self.session().document().map(|doc| doc.numbered_pages().map(|p| p.name.to_string()).collect()).unwrap_or_default();
        let id = match ids.as_slice() {
            [only] => *only,
            _ => {
                self.ui.insert.links = Some(LinksDialog { page, ids, rows: vec![Row::made()], selected: 0, error: None, pages });
                return Ok(());
            }
        };
        let answer = self.execute("hyperlink.list", &json!({"id": id, "page": page}))?;
        let text = |l: &Value, key: &str| l.get(key).and_then(Value::as_str).unwrap_or("").to_owned();
        let rows: Vec<Row> = answer
            .get("links")
            .and_then(Value::as_array)
            .map(|list| {
                list.iter()
                    .map(|l| Row {
                        name: l.get("name").and_then(Value::as_str).map(str::to_owned),
                        description: text(l, "description"),
                        address: text(l, "address"),
                        sub_address: text(l, "sub_address"),
                        default: l.get("default").and_then(Value::as_bool).unwrap_or(false),
                    })
                    .collect()
            })
            .unwrap_or_default();
        // A shape with no link starts with one empty row, so that the boxes are there to type in.
        let rows = if rows.is_empty() { vec![Row::made()] } else { rows };
        self.ui.insert.links = Some(LinksDialog { page, ids, rows, selected: 0, error: None, pages });
        Ok(())
    }

    pub(crate) fn close_links(&mut self) {
        self.ui.insert.links = None;
    }

    /// OK: one `hyperlink.set` with the draft for one shape, one `hyperlink.add` with its rows for several, and the dialog closes; a refusal is said in the dialog, which stays.
    /// Several shapes and no row that goes anywhere send nothing.
    fn apply_links(&mut self) {
        let Some(dialog) = self.ui.insert.links.clone() else { return };
        let links = dialog.links();
        let sent = match dialog.ids.as_slice() {
            // The dialog's OK names its step as the reference app does, whichever way it sends it.
            [id] => self.execute("hyperlink.set", &json!({"id": id, "page": dialog.page, "links": links, "label": undo_label::INSERT_HYPERLINKS})),
            _ if links.is_empty() => Ok(Value::Null),
            ids => self.execute("hyperlink.add", &json!({"ids": ids, "page": dialog.page, "links": links})),
        };
        match sent {
            Ok(answer) => {
                self.close_links();
                if let Some(words) = skipped_words(&answer) {
                    self.set_notice(&words);
                }
            }
            Err(e) => {
                if let Some(open) = self.ui.insert.links.as_mut() {
                    open.error = Some(e.to_string());
                }
            }
        }
    }

    pub(crate) fn links_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut dialog) = self.ui.insert.links.take() else { return };
        let screen = ctx.content_rect();
        let width = (screen.width() - 60.0).clamp(300.0, 560.0);
        let mut pressed = Pressed::default();
        if !egui::Popup::is_any_open(ctx) && ctx.memory(|m| m.focused().is_none()) && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
            pressed.ok = true;
        }
        let mut seen: Vec<(String, egui::Rect, bool)> = Vec::new();
        let modal = egui::Modal::new(Id::unique("hyperlinks_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            ui.label(RichText::new("Hyperlinks").font(theme::font(size::TAB + 1.0)).color(t.text));
            ui.add_space(8.0);
            // What the list is for: the one shape's links, or the links to add to several, which keep their own.
            let words = if dialog.adding() {
                format!("Hyperlinks to add to the {} shapes selected (the links they have are kept)", dialog.ids.len())
            } else {
                "Hyperlinks of this shape".to_owned()
            };
            let head = ui.label(RichText::new(words).font(theme::font(size::LABEL)).color(t.text_dim));
            seen.push(("links.heading".to_owned(), head.rect, true));
            ui.add_space(2.0);
            egui::ScrollArea::vertical().id_salt("hyperlinks_list").max_height(112.0).auto_shrink([false, true]).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                for (at, row) in dialog.rows.iter().enumerate() {
                    if list_row(ui, &t, &row.caption(at), at == dialog.selected, format!("links.row.{at}"), &mut seen) {
                        dialog.selected = at;
                    }
                }
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                for (label, key, set) in [("New", "links.new", 0), ("Delete", "links.delete", 1), ("Default", "links.default", 2)] {
                    let b = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(72.0, 24.0)));
                    seen.push((key.to_owned(), b.rect, true));
                    if b.clicked() {
                        match set {
                            0 => pressed.new = true,
                            1 => pressed.delete = true,
                            _ => pressed.default = true,
                        }
                    }
                }
            });
            ui.add_space(8.0);
            let pages = dialog.pages.clone();
            let selected = dialog.selected;
            if let Some(row) = dialog.rows.get_mut(selected) {
                edit_row(ui, &t, "Address", &mut row.address, "links.address", &mut seen);
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(ui.available_width() - 120.0);
                        edit_row(ui, &t, "Sub-address", &mut row.sub_address, "links.sub_address", &mut seen);
                    });
                    ui.vertical(|ui| {
                        ui.add_space(18.0);
                        let from = egui::ComboBox::from_id_salt("links_page")
                            .selected_text(RichText::new("Page").font(theme::font(size::LABEL)))
                            .width(110.0);
                        let shown = from.show_ui(ui, |ui| {
                            for name in &pages {
                                if ui.selectable_label(false, name).clicked() {
                                    row.sub_address.clone_from(name);
                                }
                            }
                        });
                        shown.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, "Page"));
                        seen.push(("links.page".to_owned(), shown.response.rect, true));
                    });
                });
                edit_row(ui, &t, "Description", &mut row.description, "links.description", &mut seen);
            }
            if let Some(error) = &dialog.error {
                ui.add_space(4.0);
                ui.label(RichText::new(error.as_str()).font(theme::font(size::LABEL)).color(t.notice_text));
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                for (label, key, ok) in [("OK", "links.ok", true), ("Cancel", "links.cancel", false)] {
                    let b = ui.add(egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(84.0, 26.0)));
                    seen.push((key.to_owned(), b.rect, true));
                    if b.clicked() {
                        if ok { pressed.ok = true } else { pressed.cancel = true }
                    }
                }
            });
        });
        crate::ask::keep_centred(ctx, modal.response.rect);
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        if !egui::Popup::is_any_open(ctx) && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            pressed.cancel = true;
        }
        if pressed.new {
            dialog.rows.push(Row::made());
            dialog.selected = dialog.rows.len() - 1;
            dialog.error = None;
        }
        if pressed.delete && dialog.selected < dialog.rows.len() {
            dialog.rows.remove(dialog.selected);
            dialog.selected = dialog.selected.min(dialog.rows.len().saturating_sub(1));
            dialog.error = None;
        }
        // Default marks the row chosen and clears the others: one link is the default.
        if pressed.default {
            let chosen = dialog.selected;
            for (at, row) in dialog.rows.iter_mut().enumerate() {
                row.default = at == chosen && !row.default;
            }
        }
        self.ui.insert.links = Some(dialog);
        if pressed.cancel {
            self.close_links();
        } else if pressed.ok {
            self.apply_links();
        }
    }

    /// Follows the first link of shape `id` on a page the way a Ctrl+click does. → whether the shape had a link: `false` leaves the click to what it did before (the shape joins the selection).
    /// A link that is refused (a file, another program) is the notice, in the engine's words, and is still a link: the click did what it could.
    pub(crate) fn follow_link_of(&mut self, page: u32, id: u32) -> bool {
        let has = self
            .execute("hyperlink.list", &json!({"id": id, "page": page}))
            .ok()
            .and_then(|a| a.get("links").and_then(Value::as_array).map(|l| !l.is_empty()))
            .unwrap_or(false);
        if !has {
            return false;
        }
        match self.execute("hyperlink.follow", &json!({"id": id, "page": page})) {
            Ok(go) => self.go_to_link(&go),
            Err(e) => self.set_notice(&e.to_string()),
        }
        true
    }

    /// Follows the link `name` of shape `id`, as the row of its name in the shape's right-click menu does: a click's follow.
    pub(crate) fn follow_named_link(&mut self, page: u32, id: u32, name: &str) {
        match self.execute("hyperlink.follow", &json!({"id": id, "page": page, "link": name})) {
            Ok(go) => self.go_to_link(&go),
            Err(e) => self.set_notice(&e.to_string()),
        }
    }

    /// Does what a click on a link does with what the engine said of it (`hyperlink.follow`'s answer): shows the page or the shape of this drawing, or has the next frame hand the address to the
    /// system. A click a program sent opens no address and says so.
    pub(crate) fn go_to_link(&mut self, go: &Value) {
        let kind = go.get("kind").and_then(Value::as_str).unwrap_or("");
        let target_page = go.get("target_page").and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok());
        match (kind, target_page) {
            ("page", Some(page)) => {
                if let Err(e) = self.execute("page.select", &json!({"id": page})) {
                    self.set_notice(&e.to_string());
                }
            }
            ("shape", Some(page)) => match self.execute("page.select", &json!({"id": page})) {
                Ok(_) => {
                    if let Some(shape) = go.get("target_shape").and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok()) {
                        self.select(&[shape]);
                    }
                }
                Err(e) => self.set_notice(&e.to_string()),
            },
            ("web" | "mail", _) => {
                if let Some(url) = go.get("url").and_then(Value::as_str) {
                    if self.automated() {
                        self.refuse_programs_click(url);
                    } else {
                        self.ui.insert.open_url = Some(url.to_owned());
                    }
                }
            }
            _ => self.set_notice("The link goes nowhere DiaCraft follows."),
        }
    }

    /// The `window.followLink {id}` command, and refuses in words for a shape with none: a link of this drawing is followed as a click follows it; a web, FTP or mail address is **answered and not
    /// opened**, with `opened: false` and a `note` that says only a person's click opens one. A program started with `--automation-open-links` has it opened under the same rules (`opened: true`: it
    /// passed the last check and was handed to the system; a browser that could not be started is then said in the status bar).
    pub(crate) fn command_follow_link(&mut self, id: u32) -> Result<Value> {
        const ID: &str = "window.followLink";
        let page = self.current_page().ok_or_else(|| bad(ID, "no document open"))?;
        let mut go = self.execute("hyperlink.follow", &json!({"id": id, "page": page}))?;
        let address = go.get("url").and_then(Value::as_str).map(str::to_owned);
        let Some(url) = address else {
            self.go_to_link(&go);
            return Ok(go);
        };
        let refused = if self.automation_open_links {
            // One address waits at a time: a second in the same frame would take the first one's place.
            match self.can_open_address(&url) {
                Ok(()) if self.ui.insert.open_url.is_some() => Some("another address is still being opened: try again when it has opened".to_owned()),
                Ok(()) => None,
                Err(why) => Some(why),
            }
        } else {
            Some(
                "this call opened nothing: only a person's click opens an address, unless DiaCraft was started with --automation-open-links"
                    .to_owned(),
            )
        };
        if let Some(map) = go.as_object_mut() {
            map.insert("opened".to_owned(), json!(refused.is_none()));
            if let Some(note) = &refused {
                map.insert("note".to_owned(), json!(note));
            }
        }
        match refused {
            None => self.ui.insert.open_url = Some(url),
            Some(why) if self.automation_open_links => self.set_notice(&format!("The address was not opened: {why}.")),
            Some(_) => {}
        }
        Ok(go)
    }
}

/// The notice an add gives when it passed over shapes (`hyperlink.add`'s `skipped`): how many, on locked layers. `None` when it passed over none.
fn skipped_words(answer: &Value) -> Option<String> {
    let skipped = answer.get("skipped").and_then(Value::as_array).map_or(0, Vec::len);
    if skipped == 0 {
        return None;
    }
    let linked = answer.get("ids").and_then(Value::as_array).map_or(0, Vec::len);
    let shapes = |n: usize| if n == 1 { format!("{n} shape") } else { format!("{n} shapes") };
    let (on, was) = if skipped == 1 { ("a locked layer", "was") } else { ("locked layers", "were") };
    Some(format!("Hyperlinks added to {}; {} on {on} {was} skipped.", shapes(linked), shapes(skipped)))
}

pub(crate) fn heading(ui: &mut Ui, t: &Tokens, words: &str) {
    ui.label(RichText::new(words).font(theme::font(size::LABEL)).color(t.text_dim));
    ui.add_space(2.0);
}

/// A selectable row of a list, as wide as the list. → whether it was pressed. A caption wider than the row is cut at its edge.
pub(crate) fn list_row(ui: &mut Ui, t: &Tokens, label: &str, on: bool, key: String, seen: &mut Vec<(String, egui::Rect, bool)>) -> bool {
    // An overlay's rows sense the drag as well as the click, so that a press on one never reaches the drawing under the dialog.
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width().max(60.0), ROW_H), Sense::click_and_drag());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::ListItem, true, on, label));
    let painter = ui.painter_at(rect);
    if on {
        painter.rect_filled(rect, CornerRadius::same(3), t.accent_soft);
    } else if resp.hovered() {
        painter.rect_filled(rect, CornerRadius::same(3), t.hover);
    }
    if resp.has_focus() {
        painter.rect_stroke(rect.shrink(0.5), CornerRadius::same(3), Stroke::new(1.0, t.accent), StrokeKind::Inside);
    }
    painter.text(egui::pos2(rect.left() + 8.0, rect.center().y), egui::Align2::LEFT_CENTER, label, theme::font(size::LABEL), t.text);
    seen.push((key, rect, true));
    resp.clicked()
}

/// A labelled single-line box, as wide as the dialog. The box is noted under `key` for the tests and `ui.inspect`.
pub(crate) fn edit_row(ui: &mut Ui, t: &Tokens, label: &str, text: &mut String, key: &str, seen: &mut Vec<(String, egui::Rect, bool)>) {
    heading(ui, t, label);
    let out = TextEdit::singleline(text)
        .font(theme::font(size::LABEL))
        .text_color(t.text)
        .desired_width(ui.available_width())
        .char_limit(MAX_CHARS)
        .show(ui);
    out.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, label));
    seen.push((key.to_owned(), out.response.rect, true));
    ui.add_space(4.0);
}
