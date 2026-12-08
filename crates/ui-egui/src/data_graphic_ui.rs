//! Data, Data Graphics, the gallery: the sixteen data graphic styles of DiaCraft's own.
//!
//! The window is thin. A tile sends `data_graphic.apply` for the shapes selected on the page on view, with the field chosen when the style follows one, and No Data Graphic sends
//! `data_graphic.remove`. **The five styles that follow a field stand under their own heading, and the field they follow is chosen above them** from the Shape Data of the first shape
//! selected; the other eleven show their sample values and say so. A style that follows a number waits for a number or currency field.
//!
//! **A tile's picture is the style itself**, the engine's sample of it (`draw::data_graphic::sample`) drawn by the renderer, so a tile cannot show a figure the command does not make. The
//! pictures are made the first time the menu opens at a screen's scale and are kept.

use std::collections::{HashMap, HashSet};

use diacraft_engine::draw::data_graphic::{self, Design, Follows};
use diacraft_engine::draw::shapedata::{self, Kind};
use diacraft_render::{Renderer, View};
use egui::{ColorImage, Context, CornerRadius, Rect, RichText, Sense, Stroke, StrokeKind, TextureHandle, TextureOptions, Ui, pos2, vec2};
use serde_json::json;

use crate::app::DiacraftApp;
use crate::ribbon::controls::{Cx, chosen};
use crate::theme::{self, size};
use crate::widgets;

/// The tiles in a row of the gallery, and a tile's size in points.
const COLUMNS: usize = 4;
const TILE: egui::Vec2 = vec2(84.0, 48.0);
const GAP: f32 = 6.0;
/// The most fields the menu offers; a shape with more says so.
const MAX_FIELDS_SHOWN: usize = 24;

/// The width the menu has for its tiles, in points.
pub(crate) const WIDTH: f32 = COLUMNS as f32 * TILE.x + (COLUMNS as f32 - 1.0) * GAP + 16.0;

/// What the window keeps of the gallery.
#[derive(Default)]
pub struct DataGraphicsState {
    /// The pictures of the tiles, by style and by the pixels across they were drawn at.
    pictures: HashMap<(&'static str, u32), TextureHandle>,
    /// The Shape Data row a person chose for the styles that follow a field.
    field: Option<String>,
}

impl DataGraphicsState {
    /// How many pictures are kept.
    pub fn pictures_kept(&self) -> usize {
        self.pictures.len()
    }
}

impl std::fmt::Debug for DataGraphicsState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DataGraphicsState").field("pictures", &self.pictures.len()).field("field", &self.field).finish()
    }
}

/// The picture of a style that fits a tile of `pixels` across and down, or `None` when it could not be drawn.
fn draw_picture(ctx: &Context, renderer: &mut Renderer, design: &Design, pixels: (u32, u32)) -> Option<TextureHandle> {
    let doc = data_graphic::sample(design.id).ok()?;
    let page = doc.first_foreground_page()?.id;
    // The sample's page is the style's field and a margin round it, in inches.
    let across = (design.size.0 + 12.0) / data_graphic::UNITS_PER_INCH;
    let down = (design.size.1 + 12.0) / data_graphic::UNITS_PER_INCH;
    let per_inch = (f64::from(pixels.0) / across).min(f64::from(pixels.1) / down);
    let view = View::fit_page(&doc, page, per_inch)?;
    let rendered = renderer.render(&doc, page, &view);
    let size = [usize::try_from(rendered.width).ok()?, usize::try_from(rendered.height).ok()?];
    if rendered.rgba_premul.len() != size[0].checked_mul(size[1])?.checked_mul(4)? {
        return None;
    }
    let image = ColorImage::from_rgba_premultiplied(size, &rendered.rgba_premul);
    Some(ctx.load_texture(format!("data-graphic-tile-{}-{}", design.id, pixels.0), image, TextureOptions::LINEAR))
}

/// A field the menu offers: its row, its label, and whether it holds a number a style may draw.
struct Choice {
    row: String,
    label: String,
    number: bool,
}

/// What the gallery works on: the shapes selected, the fields of the first (of the shape it shows, when it is a graphic), and the style it has.
#[derive(Default)]
struct Selected {
    page: Option<u32>,
    ids: Vec<u32>,
    fields: Vec<Choice>,
    current: Option<String>,
    has_graphic: bool,
}

impl DiacraftApp {
    /// How many pictures of data graphic styles are kept.
    pub fn data_graphic_pictures_kept(&self) -> usize {
        self.ui.data_graphics.pictures_kept()
    }

    fn data_graphic_selection(&self) -> Selected {
        let Some(page) = self.page_on_view() else { return Selected::default() };
        let ids: Vec<u32> = if self.ui.edit.selection_page() == Some(page) { self.ui.edit.selection().to_vec() } else { Vec::new() };
        let mut out = Selected { page: Some(page), ids, ..Selected::default() };
        let (Some(doc), Some(first)) = (self.session.document(), out.ids.first().copied()) else { return out };
        // The page's graphics, in one walk of it for each frame the menu is open.
        let graphics = data_graphic::list(doc, page, None).unwrap_or_default();
        let shown = graphics.iter().find(|g| g.graphic == first || g.shape == Some(first));
        // A graphic selected stands for the shape it shows.
        let host = shown.and_then(|g| (g.graphic == first).then_some(g.shape).flatten()).unwrap_or(first);
        out.current = shown.map(|g| g.design.clone());
        let named: HashSet<u32> = out.ids.iter().copied().collect();
        out.has_graphic = graphics.iter().any(|g| named.contains(&g.graphic) || g.shape.is_some_and(|s| named.contains(&s)));
        if let Ok(listed) = shapedata::read_fields(doc, page, host) {
            out.fields = listed
                .fields
                .iter()
                .filter(|f| !f.invisible)
                .map(|f| Choice {
                    row: f.row.clone(),
                    label: if f.label.trim().is_empty() { f.row.clone() } else { f.label.clone() },
                    number: f.known && matches!(f.kind, Kind::Number | Kind::Currency),
                })
                .collect();
        }
        out
    }

    /// The pictures of the tiles at `pixels`, drawing those not kept.
    fn data_graphic_pictures(&mut self, ctx: &Context, pixels: (u32, u32)) -> Vec<Option<TextureHandle>> {
        let mut renderer = None;
        let mut out = Vec::with_capacity(data_graphic::designs().len());
        for design in data_graphic::designs() {
            let key = (design.id, pixels.0);
            let picture = match self.ui.data_graphics.pictures.get(&key) {
                Some(picture) => Some(picture.clone()),
                None => {
                    let made = draw_picture(ctx, renderer.get_or_insert_with(Renderer::new), design, pixels);
                    if let Some(picture) = &made {
                        self.ui.data_graphics.pictures.insert(key, picture.clone());
                    }
                    made
                }
            };
            out.push(picture);
        }
        out
    }
}

/// One tile: a press on it applies the style.
struct Tile<'a> {
    design: &'a Design,
    picture: Option<TextureHandle>,
    current: bool,
    /// The field the style follows, or why the tile is quiet.
    word: Result<Option<String>, &'static str>,
}

fn tile(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, selected: &Selected, spec: &Tile<'_>) {
    let enabled = spec.word.is_ok();
    let (rect, resp) = ui.allocate_exact_size(TILE, if enabled { Sense::click() } else { Sense::hover() });
    widgets::name_toggle(&resp, enabled, spec.current, spec.design.name);
    let t = &cx.t;
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(3), t.input_fill);
    if let Some(picture) = &spec.picture {
        let drawn = picture.size_vec2() / ui.ctx().pixels_per_point();
        let fit = (rect.shrink(2.0).size() / drawn.max(vec2(1.0, 1.0))).min_elem().min(1.0);
        let at = Rect::from_center_size(rect.center(), drawn * fit);
        // A quiet tile shows no figure, only the quiet fill, as the other galleries' quiet tiles do.
        if enabled {
            painter.image(picture.id(), at, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), t.picture_tint);
        } else {
            painter.rect_filled(rect.shrink(2.0), CornerRadius::same(2), t.icon_fill_disabled);
        }
    }
    let ring = if spec.current {
        Stroke::new(2.0, t.accent)
    } else if resp.hovered() && enabled {
        Stroke::new(1.5, t.accent_hover)
    } else {
        Stroke::new(1.0, t.input_border)
    };
    painter.rect_stroke(rect, CornerRadius::same(3), ring, StrokeKind::Inside);
    // The keyboard's focus is a second ring inside the first, so that it shows on the style the shape has as on any other.
    if resp.has_focus() {
        painter.rect_stroke(rect.shrink(3.0), CornerRadius::same(2), Stroke::new(1.5, t.accent), StrokeKind::Inside);
    }
    let words = match &spec.word {
        Ok(Some(field)) => format!("{}: follows the field {field}", spec.design.name),
        Ok(None) => format!("{}: shows its sample values and follows no field", spec.design.name),
        Err(why) => format!("{} ({why})", spec.design.name),
    };
    resp.clone().on_hover_text(words);
    app.note(format!("menu.datagraphic.{}", spec.design.id), rect, enabled);
    if resp.clicked() && enabled {
        let mut params = json!({"design": spec.design.id, "ids": selected.ids, "page": selected.page});
        if let (Some(map), Ok(Some(_))) = (params.as_object_mut(), &spec.word)
            && let Some(row) = app.ui.data_graphics.field.clone()
        {
            map.insert("field".to_owned(), json!(row));
        }
        app.run_ribbon_params(ui.ctx(), "data_graphic.apply", &params);
        chosen(app, ui);
    }
}

fn heading(ui: &mut Ui, cx: Cx, text: &str) {
    ui.label(RichText::new(text).font(theme::font(size::LABEL)).color(cx.t.text_dim));
}

/// A row of the menu that is a button: its caption, whether it is the one on, and what a press does.
fn row(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, name: &str, caption: &str, enabled: bool, on: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(WIDTH - 16.0, 22.0), if enabled { Sense::click() } else { Sense::hover() });
    widgets::name_toggle(&resp, enabled, on, caption);
    widgets::paint_button_bg(ui, rect, &resp, enabled, on, &cx.t, 3);
    let colour = if enabled { cx.t.text } else { cx.t.text_disabled };
    let shown: String = caption.chars().take(48).collect();
    ui.painter().text(pos2(rect.left() + 8.0, rect.center().y), egui::Align2::LEFT_CENTER, shown, theme::font(size::LABEL), colour);
    app.note(name.to_owned(), rect, enabled);
    resp.clicked() && enabled
}

/// A grid of tiles, four across.
fn grid(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, selected: &Selected, tiles: Vec<Tile<'_>>) {
    for line in tiles.chunks(COLUMNS) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            for spec in line {
                tile(app, ui, cx, selected, spec);
            }
        });
        ui.add_space(2.0);
    }
}

/// The inside of the Data Graphics menu.
pub(crate) fn gallery_menu(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx) {
    let selected = app.data_graphic_selection();
    let usable = app.command_enabled("data_graphic.apply").is_ok() && !selected.ids.is_empty();
    // The field chosen, if the shape has it, else its first number, else its first.
    let held = app.ui.data_graphics.field.as_deref().and_then(|row| selected.fields.iter().find(|f| f.row == row));
    let followed = held.or_else(|| selected.fields.iter().find(|f| f.number)).or_else(|| selected.fields.first());
    let (followed_row, followed_label, followed_number) =
        followed.map_or((None, None, false), |f| (Some(f.row.clone()), Some(f.label.clone()), f.number));
    app.ui.data_graphics.field = followed_row;
    // The pixels a tile takes on this screen, so that a picture is as sharp as the screen is.
    let scale = ui.ctx().pixels_per_point();
    let pixels = |points: f32| (points * scale).round().clamp(16.0, 512.0) as u32;
    let pictures = app.data_graphic_pictures(ui.ctx(), (pixels(TILE.x - 4.0), pixels(TILE.y - 4.0)));

    if !usable {
        heading(ui, cx, "Select a shape to give it a data graphic.");
    } else if selected.fields.is_empty() {
        heading(ui, cx, "The shape has no Shape Data, which the five linked styles follow.");
    } else {
        heading(ui, cx, "Field the linked styles follow");
        for choice in selected.fields.iter().take(MAX_FIELDS_SHOWN) {
            let on = app.ui.data_graphics.field.as_deref() == Some(choice.row.as_str());
            let kind = if choice.number { "number" } else { "text" };
            let caption = format!("{} ({kind})", choice.label);
            if row(app, ui, cx, &format!("menu.datagraphic.field.{}", choice.row), &caption, true, on) {
                app.ui.data_graphics.field = Some(choice.row.clone());
                ui.ctx().request_repaint();
            }
        }
        if selected.fields.len() > MAX_FIELDS_SHOWN {
            heading(ui, cx, "More fields: set one with the data_graphic.apply command.");
        }
    }
    ui.add_space(4.0);
    let followed_label = followed_label.filter(|_| usable);
    let designs: Vec<(&'static Design, Option<TextureHandle>)> = data_graphic::designs().iter().zip(pictures).collect();
    let current = selected.current.clone();
    let make = |linked: bool| -> Vec<Tile<'static>> {
        designs
            .iter()
            .filter(|(d, _)| d.follows.is_some() == linked)
            .map(|(design, picture)| {
                let word = match (usable, design.follows, &followed_label) {
                    (false, ..) => Err("select a shape"),
                    (true, None, _) => Ok(None),
                    (true, Some(_), None) => Err("the shape has no Shape Data field to follow"),
                    (true, Some(Follows::Number), Some(_)) if !followed_number => Err("choose a number or currency field"),
                    (true, Some(_), Some(label)) => Ok(Some(label.clone())),
                };
                Tile { design, picture: picture.clone(), current: current.as_deref() == Some(design.id), word }
            })
            .collect()
    };
    let (linked, samples) = (make(true), make(false));
    heading(ui, cx, "Follow the chosen field");
    grid(app, ui, cx, &selected, linked);
    ui.add_space(4.0);
    heading(ui, cx, "Show sample values (follow no field)");
    grid(app, ui, cx, &selected, samples);
    ui.add_space(4.0);
    let removable = usable && selected.has_graphic;
    if row(app, ui, cx, "menu.datagraphic.none", "No Data Graphic", removable, false) {
        let params = json!({"ids": selected.ids, "page": selected.page});
        app.run_ribbon_params(ui.ctx(), "data_graphic.remove", &params);
        chosen(app, ui);
    }
}
