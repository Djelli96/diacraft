//! The theme colour sets in the Design tab's Variants gallery, Colors menu (`docs/editing-commands.md`).
//!
//! Under the four colour variants of the page's theme the menu lists the 24 sets of the engine (`diacraft_engine::theme::color_sets`). A row shows the set's name, its landscape (drawn
//! from `color_set_art.rs`, in the set's own inks, never a picture), its six accents and its two pairs: the light background with the text that goes on it, and the dark one with its
//! own. A press sends `theme.color_set` for the page on view, the set the page has is marked, and the pointer on a row shows the set on the page (`theme_preview.rs`: a preview is no
//! edit). The window holds nothing of a set: the colours are the engine's and the page's choice is read from the drawing.

use diacraft_engine::formatting::Rgb;
use diacraft_engine::theme::{ColorSet, PreviewRequest, Selection, color_sets, selection_of};
use egui::epaint::{Mesh, Shape};
use egui::{Align2, Color32, CornerRadius, Painter, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use serde_json::json;

use super::color_set_art::{ART_HEIGHT, ART_WIDTH, Piece, motif};
use super::controls::{Cx, chosen};
use crate::app::DiacraftApp;
use crate::edit::geom::triangulate;
use crate::theme::{self, size};
use crate::widgets::{self, label_colour, paint_button_bg};

/// The width the Colors menu is at least, in points: a row's landscape, its six accents and its two pairs.
pub(super) const WIDTH: f32 = 276.0;

/// The height of a row.
const ROW_HEIGHT: f32 = 44.0;
/// The landscape of a row, in points, at the full width: the shape of a board's picture.
const ART: egui::Vec2 = vec2(104.0, 104.0 * ART_HEIGHT / ART_WIDTH);
/// The side of an accent's swatch and the gap between two.
const SWATCH: f32 = 10.0;
const SWATCH_GAP: f32 = 2.0;
/// The size of the chip that holds a pair.
const PAIR: egui::Vec2 = vec2(24.0, 14.0);

fn colour(Rgb(r, g, b): Rgb) -> Color32 {
    theme::document_colour(r, g, b)
}

/// The colour of the set's accent `n` (1 to 6): the sky's for a number past them.
fn ink(set: &ColorSet, n: u8) -> Color32 {
    colour(set.accents().get(usize::from(n.saturating_sub(1))).copied().unwrap_or_else(|| set.light_background()))
}

/// A filled simple polygon: cut into triangles, with an outline of its own colour that softens its edges.
fn fill_polygon(painter: &Painter, points: Vec<Pos2>, fill: Color32) {
    let corners: Vec<(f64, f64)> = points.iter().map(|p| (f64::from(p.x), f64::from(p.y))).collect();
    let mut mesh = Mesh::default();
    for p in &points {
        mesh.colored_vertex(*p, fill);
    }
    for [a, b, c] in triangulate(&corners) {
        if let (Ok(a), Ok(b), Ok(c)) = (u32::try_from(a), u32::try_from(b), u32::try_from(c)) {
            mesh.add_triangle(a, b, c);
        }
    }
    painter.add(Shape::mesh(mesh));
    painter.add(Shape::closed_line(points, Stroke::new(0.75, fill)));
}

/// The landscape of `set` in `area`: its sky, then its pieces back to front, clipped to the area.
fn paint_motif(painter: &Painter, area: Rect, set: &ColorSet) {
    let painter = painter.with_clip_rect(area);
    painter.rect_filled(area, CornerRadius::ZERO, colour(set.light_background()));
    let (sx, sy) = (area.width() / ART_WIDTH, area.height() / ART_HEIGHT);
    let at = |(x, y): (i16, i16)| pos2(area.left() + f32::from(x) * sx, area.top() + f32::from(y) * sy);
    let radius = |(x, y): (i16, i16)| vec2(f32::from(x) * sx, f32::from(y) * sy);
    for piece in motif(set.id()).unwrap_or_default() {
        match *piece {
            Piece::Area(i, points) => fill_polygon(&painter, points.iter().map(|p| at(*p)).collect(), ink(set, i)),
            Piece::Disc(i, centre, r) => {
                painter.add(Shape::ellipse_filled(at(centre), radius(r), ink(set, i)));
            }
            Piece::Ring(i, centre, r, width) => {
                painter.add(Shape::ellipse_stroke(at(centre), radius(r), Stroke::new((f32::from(width) * sy).max(0.6), ink(set, i))));
            }
        }
    }
}

/// A pair: a chip of the background with "Aa" in the text colour that goes on it.
fn paint_pair(painter: &Painter, chip: Rect, background: Color32, text: Color32, outline: Color32, font: f32) {
    painter.rect(chip, CornerRadius::same(2), background, Stroke::new(1.0, outline), StrokeKind::Outside);
    painter.text(chip.center(), Align2::CENTER_CENTER, "Aa", theme::font(font), text);
}

/// One row: its place, its states and what is drawn of the set. The row shrinks with a menu narrower than [`WIDTH`] (one cut to the room beside its parent), so that nothing runs past it.
fn row(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, set: &ColorSet, held: Option<Selection>, enabled: bool) {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT), if enabled { Sense::click() } else { Sense::hover() });
    let current = enabled && held.is_some_and(|s| s.colours == set.scheme());
    widgets::name_toggle(&resp, enabled, current, set.name());
    paint_button_bg(ui, rect, &resp, enabled, current, &cx.t, 3);
    let scale = (rect.width() / WIDTH).min(1.0);
    let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    let art = Rect::from_min_size(pos2(rect.left() + 6.0 * scale, rect.center().y - ART.y * scale / 2.0), ART * scale);
    paint_motif(&painter, art, set);
    painter.rect_stroke(art, CornerRadius::ZERO, Stroke::new(1.0, cx.t.input_border), StrokeKind::Outside);
    let left = art.right() + 8.0 * scale;
    painter.text(
        pos2(left, rect.top() + 13.0),
        Align2::LEFT_CENTER,
        set.name(),
        theme::font(size::LABEL * scale.max(0.8)),
        label_colour(&cx.t, enabled),
    );
    let bottom = rect.top() + 31.0;
    let mut x = left;
    for accent in set.accents() {
        let chip = Rect::from_min_size(pos2(x, bottom - SWATCH * scale / 2.0), vec2(SWATCH, SWATCH) * scale);
        painter.rect(chip, CornerRadius::same(1), colour(accent), Stroke::new(1.0, cx.t.input_border), StrokeKind::Outside);
        x += (SWATCH + SWATCH_GAP) * scale;
    }
    x += 6.0 * scale;
    for (background, text) in [(set.light_background(), set.text_on_light()), (set.dark_background(), set.text_on_dark())] {
        let chip = Rect::from_min_size(pos2(x, bottom - PAIR.y * scale / 2.0), PAIR * scale);
        paint_pair(&painter, chip, colour(background), colour(text), cx.t.input_border, size::GROUP * scale);
        x += (PAIR.x + 3.0) * scale;
    }
    app.note(format!("menu.colorset.{}", set.id()), rect, enabled);
    app.note(format!("menu.colorset.{}.art", set.id()), art, enabled);
    // A press on the page's own set, at its own order of accents, changes nothing, and nothing is previewed.
    if enabled && resp.hovered() && !(current && held.is_some_and(|s| s.variation_colours == 0)) {
        app.ask_theme_preview(PreviewRequest::ColorSet { id: set.id().to_owned() });
    }
    let pressed = resp.clicked() && enabled;
    resp.on_hover_text(format!("{}: {}", set.name(), set.motif));
    if pressed && let Some(page) = app.current_page() {
        app.run_ribbon_params(ui.ctx(), "theme.color_set", &json!({"set": set.id(), "page": page}));
        chosen(app, ui);
    }
}

/// The colour sets under the colour variants of the Colors menu: a heading and a row for each set of the engine.
pub(super) fn rows(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx) {
    let enabled = app.command_enabled("theme.color_set").is_ok();
    let held = app.page_on_view().and_then(|page| app.session.document().and_then(|doc| selection_of(doc, page))).filter(Selection::is_themed);
    ui.label(RichText::new("Color Sets").font(theme::font(size::GROUP)).color(cx.t.text_dim));
    for set in color_sets() {
        row(app, ui, cx, set, held, enabled);
    }
}
