//! Data > Data Graphics in the window. The pointer and the keyboard are given to egui as a person's would be; what is checked is the
//! drawing the commands changed and what the window drew.

use egui::{Key, Modifiers, Rect, Shape as Painted};
use serde_json::{Value as Json, json};

use crate::editing::{edit_window, key};
use crate::support::{Rest, Window, click, elements_named, press, run_command};

/// The five styles that follow a field, in the order the menu holds them, then the eleven that show their sample.
const LINKED: [&str; 5] = ["estuary-gauge", "ink-reservoir", "tidal-orbit", "harbor-dial", "sail-tag"];
const SAMPLES: [&str; 11] = [
    "reef-beads",
    "lantern-states",
    "salt-horizon",
    "shingle-stack",
    "quill-tally",
    "sedge-flags",
    "pearl-steps",
    "kelp-spark",
    "cove-signal",
    "mica-meter",
    "current-split",
];

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

fn click_on(w: &mut Window, name: &str) {
    let pos = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, pos);
    w.rest();
}

fn run(w: &mut Window, id: &str, params: Json) -> Json {
    w.state_mut().execute(id, &params).unwrap_or_else(|e| panic!("{id}: {e}"))
}

fn graphics(w: &mut Window) -> Vec<Json> {
    run(w, "data_graphic.list", json!({"page": 1}))["graphics"].as_array().unwrap().clone()
}

/// A window on the Data tab with a rectangle that has a text, a number and a second number, selected, and another with a text only.
fn window_with_data(size: [f32; 2]) -> (Window, u32, u32) {
    let mut w = edit_window(size);
    let drop =
        |w: &mut Window, x: f64| run(w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": 6.0}))["id"].as_u64().unwrap() as u32;
    let (a, b) = (drop(&mut w, 2.5), drop(&mut w, 6.0));
    run(
        &mut w,
        "shapedata.define",
        json!({"id": a, "fields": [
            {"label": "Owner", "name": "Owner", "type": "string", "value": "Ann", "sort_key": "1"},
            {"label": "Progress", "name": "Progress", "type": "number", "value": "40", "sort_key": "2"},
            {"label": "Load", "name": "Load", "type": "number", "value": "90", "sort_key": "3"}
        ]}),
    );
    run(&mut w, "shapedata.define", json!({"id": b, "fields": [{"label": "Owner", "name": "Owner", "type": "string", "value": "Bo"}]}));
    run_command(&mut w, "window.tab", json!({"tab": "Data"}));
    w.state_mut().select(&[a]);
    w.rest();
    (w, a, b)
}

fn open_gallery(w: &mut Window) {
    if w.state().element("ribbon.Data.DataGraphicCalloutsGallery").is_none() {
        click_on(w, "ribbon.Data.fold.GroupDataGraphics");
    }
    press(w, "ribbon.Data.DataGraphicCalloutsGallery");
    w.rest();
}

fn tiles(w: &Window) -> Vec<(String, Rect, bool)> {
    elements_named(w, "menu.datagraphic.")
        .into_iter()
        .filter(|(n, ..)| !n.starts_with("menu.datagraphic.field.") && n != "menu.datagraphic.none")
        .collect()
}

#[test]
fn the_data_graphics_control_opens_the_five_linked_styles_above_the_eleven_sample_styles() {
    let (mut w, _, _) = window_with_data([1400.0, 900.0]);
    assert!(enabled(&w, "ribbon.Data.DataGraphicCalloutsGallery"), "the control works");
    open_gallery(&mut w);
    let names: Vec<String> = tiles(&w).into_iter().map(|t| t.0).collect();
    let want: Vec<String> = LINKED.iter().chain(SAMPLES.iter()).map(|d| format!("menu.datagraphic.{d}")).collect();
    assert_eq!(names, want, "the linked five and then the eleven");
    let tile = |id: &str| w.state().element(&format!("menu.datagraphic.{id}")).unwrap().rect;
    assert!(tile("sail-tag").bottom() < tile("reef-beads").top(), "a heading divides them");
    assert!(tiles(&w).iter().all(|t| t.2), "every style works for a shape with a number");
    for field in ["Owner", "Progress", "Load"] {
        assert!(w.state().element(&format!("menu.datagraphic.field.{field}")).is_some(), "{field} is offered");
    }
    assert!(!enabled(&w, "menu.datagraphic.none"), "the shape has no graphic yet");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_tile_gives_the_shape_the_style_with_the_first_number_field_and_one_undo_takes_it_back() {
    let (mut w, a, _) = window_with_data([1400.0, 900.0]);
    open_gallery(&mut w);
    let steps = undo_steps(&w);
    click_on(&mut w, "menu.datagraphic.estuary-gauge");
    assert!(elements_named(&w, "menu.datagraphic.").is_empty(), "the menu closes");
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    let made = graphics(&mut w);
    assert_eq!(made.len(), 1);
    assert_eq!(
        (made[0]["shape"].as_u64(), made[0]["design"].as_str(), made[0]["field"].as_str(), made[0]["share"].as_f64()),
        (Some(u64::from(a)), Some("estuary-gauge"), Some("Progress"), Some(0.4))
    );
    assert_eq!(w.state().selection(), [a], "the shape stays selected");
    // The value changes in the Shape Data and the graphic follows.
    run(&mut w, "shapedata.set", json!({"id": a, "row": "Progress", "value": "65"}));
    assert_eq!(graphics(&mut w)[0]["share"].as_f64(), Some(0.65));
    run(&mut w, "edit.undo", json!({}));
    run(&mut w, "edit.undo", json!({}));
    assert!(graphics(&mut w).is_empty());
}

#[test]
fn the_field_chosen_in_the_menu_is_the_one_followed_and_a_sample_style_takes_none() {
    let (mut w, a, _) = window_with_data([1400.0, 900.0]);
    open_gallery(&mut w);
    click_on(&mut w, "menu.datagraphic.field.Load");
    assert!(!tiles(&w).is_empty(), "choosing a field keeps the menu open");
    click_on(&mut w, "menu.datagraphic.ink-reservoir");
    let made = graphics(&mut w);
    assert_eq!((made[0]["field"].as_str(), made[0]["share"].as_f64()), (Some("Load"), Some(0.9)));
    // A text field quiets the styles that draw a number and leaves the tag.
    open_gallery(&mut w);
    click_on(&mut w, "menu.datagraphic.field.Owner");
    for design in &LINKED[..4] {
        assert!(!enabled(&w, &format!("menu.datagraphic.{design}")), "{design} wants a number");
    }
    assert!(enabled(&w, "menu.datagraphic.sail-tag"));
    for design in SAMPLES {
        assert!(enabled(&w, &format!("menu.datagraphic.{design}")), "{design}");
    }
    click_on(&mut w, "menu.datagraphic.sail-tag");
    let made = graphics(&mut w);
    assert_eq!((made.len(), made[0]["design"].as_str(), made[0]["field"].as_str()), (1, Some("sail-tag"), Some("Owner")), "in place of the last");
    open_gallery(&mut w);
    click_on(&mut w, "menu.datagraphic.reef-beads");
    let made = graphics(&mut w);
    assert_eq!((made[0]["design"].as_str(), made[0]["linked"].as_bool()), (Some("reef-beads"), Some(false)));
    assert_eq!(made[0]["shape"].as_u64(), Some(u64::from(a)));
}

#[test]
fn the_tiles_wait_for_a_selection_and_the_number_styles_for_a_number_and_no_data_graphic_takes_it_off() {
    let (mut w, a, b) = window_with_data([1400.0, 900.0]);
    w.state_mut().select(&[]);
    w.rest();
    open_gallery(&mut w);
    assert!(tiles(&w).iter().all(|t| !t.2), "quiet with nothing selected");
    assert!(!enabled(&w, "menu.datagraphic.none"));
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(tiles(&w).is_empty(), "Escape closes the menu");
    // A shape with text only.
    w.state_mut().select(&[b]);
    w.rest();
    open_gallery(&mut w);
    for design in &LINKED[..4] {
        assert!(!enabled(&w, &format!("menu.datagraphic.{design}")), "{design}: no number field");
    }
    click_on(&mut w, "menu.datagraphic.sail-tag");
    assert_eq!(graphics(&mut w)[0]["shape"].as_u64(), Some(u64::from(b)));
    // No Data Graphic takes it off and leaves the shape.
    open_gallery(&mut w);
    assert!(enabled(&w, "menu.datagraphic.none"));
    let steps = undo_steps(&w);
    click_on(&mut w, "menu.datagraphic.none");
    assert_eq!(undo_steps(&w), steps + 1);
    assert!(graphics(&mut w).is_empty());
    assert!(w.state().session().document().unwrap().find_shape(diacraft_doc::Owner::Page(1), b).is_some());
    let _ = a;
}

#[test]
fn a_selected_graphic_stands_for_its_shape_in_the_menu() {
    let (mut w, a, _) = window_with_data([1400.0, 900.0]);
    open_gallery(&mut w);
    click_on(&mut w, "menu.datagraphic.tidal-orbit");
    let graphic = graphics(&mut w)[0]["graphic"].as_u64().unwrap() as u32;
    w.state_mut().select(&[graphic]);
    w.rest();
    open_gallery(&mut w);
    assert!(w.state().element("menu.datagraphic.field.Progress").is_some(), "the fields of the shape it shows");
    click_on(&mut w, "menu.datagraphic.harbor-dial");
    let made = graphics(&mut w);
    assert_eq!((made.len(), made[0]["shape"].as_u64(), made[0]["design"].as_str()), (1, Some(u64::from(a)), Some("harbor-dial")));
}

/// The strokes drawn on a rectangle within `tile`: `(width in tenths, colour)` of each.
fn strokes(w: &Window, tile: Rect) -> Vec<(u32, [u8; 4])> {
    fn walk(shape: &Painted, tile: Rect, out: &mut Vec<(u32, [u8; 4])>) {
        match shape {
            Painted::Vec(list) => list.iter().for_each(|s| walk(s, tile, out)),
            Painted::Rect(r) if tile.expand(0.5).contains_rect(r.rect) && r.stroke.width > 0.0 => {
                out.push(((r.stroke.width * 10.0).round() as u32, r.stroke.color.to_array()));
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &w.output().shapes {
        walk(&clipped.shape, tile, &mut out);
    }
    out
}

/// The label of the widget that has the keyboard's focus, and its place.
fn focused(w: &Window) -> Option<(String, Rect)> {
    use egui_kittest::kittest::{By, NodeT, Queryable};
    w.query_all(By::new().predicate(|node| node.is_focused()))
        .next()
        .map(|node| (node.accesskit_node().label().unwrap_or_default().to_owned(), node.rect()))
}

fn down(w: &mut Window) {
    key(w, Key::ArrowDown, Modifiers::NONE);
    for _ in 0..4 {
        w.step();
    }
    w.rest();
}

fn on_screen(w: &Window, place: Rect) -> bool {
    w.ctx.content_rect().contains_rect(place)
}

/// The keyboard alone: the ribbon button opens the menu, the arrows walk to the last tile, which scrolls into a short window, the focus shows apart from the mark of the style the shape
/// has, and Enter applies the style that has the focus.
#[test]
fn the_keyboard_opens_the_gallery_walks_to_the_last_tile_shows_where_it_is_and_applies_it() {
    use egui_kittest::kittest::Queryable;
    for size in [[1400.0, 900.0], [640.0, 380.0]] {
        let (mut w, _, _) = window_with_data(size);
        // The shape has a graphic: its tile is marked as the one it has.
        let selected = w.state().selection()[0];
        run(&mut w, "data_graphic.apply", json!({"design": "estuary-gauge", "ids": [selected], "field": "Progress"}));
        w.rest();
        if w.state().element("ribbon.Data.DataGraphicCalloutsGallery").is_none() {
            click_on(&mut w, "ribbon.Data.fold.GroupDataGraphics");
        }
        w.get_by_label("Data Graphics").focus();
        w.step();
        key(&mut w, Key::Enter, Modifiers::NONE);
        w.rest();
        assert!(!tiles(&w).is_empty(), "{size:?}: Enter opens the gallery");
        let mut reached = false;
        for _ in 0..80 {
            down(&mut w);
            if focused(&w).is_some_and(|f| f.0 == "Current Split") {
                reached = true;
                break;
            }
        }
        assert!(reached, "{size:?}: the arrows reach the last tile");
        let (_, place) = focused(&w).unwrap();
        assert!(on_screen(&w, place), "{size:?}: the last tile is scrolled onto the screen: {place:?}");
        let last = w.state().element("menu.datagraphic.current-split").unwrap().rect;
        let before = w.state().element("menu.datagraphic.mica-meter").unwrap().rect;
        let (focus_look, plain_look) = (strokes(&w, last), strokes(&w, before));
        assert!(
            focus_look.len() > plain_look.len(),
            "{size:?}: the focused tile is drawn with a ring the others lack: {focus_look:?} {plain_look:?}"
        );
        key(&mut w, Key::Enter, Modifiers::NONE);
        w.rest();
        assert_eq!(graphics(&mut w)[0]["design"].as_str(), Some("current-split"), "{size:?}: Enter applies the tile that has the focus");
        assert!(tiles(&w).is_empty(), "{size:?}: and closes the menu");
    }
}

/// The focus ring is not the mark of the style the shape has: on the marked tile the two show together, on another the mark stays where it was.
#[test]
fn the_focus_ring_shows_on_the_marked_tile_and_apart_from_it() {
    let (mut w, a, _) = window_with_data([1400.0, 900.0]);
    run(&mut w, "data_graphic.apply", json!({"design": "reef-beads", "ids": [a]}));
    w.rest();
    open_gallery(&mut w);
    // The pointer leaves the menu, so no tile is hovered.
    for _ in 0..3 {
        crate::support::move_to(&mut w, egui::pos2(4.0, 890.0));
    }
    w.rest();
    let marked = w.state().element("menu.datagraphic.reef-beads").unwrap().rect;
    let other = w.state().element("menu.datagraphic.lantern-states").unwrap().rect;
    let (marked_look, other_look) = (strokes(&w, marked), strokes(&w, other));
    assert_ne!(marked_look, other_look, "the style the shape has is marked");
    let mut seen = Vec::new();
    for _ in 0..40 {
        down(&mut w);
        let Some((label, _)) = focused(&w) else { continue };
        if label == "Reef Beads" {
            seen.push(("on the marked", strokes(&w, marked)));
        }
        if label == "Lantern States" {
            seen.push(("apart", strokes(&w, marked)));
            assert!(strokes(&w, other).len() > other_look.len(), "a ring on the focused tile");
            break;
        }
    }
    assert_eq!(seen.len(), 2, "the focus came to both tiles: {seen:?}");
    assert!(seen[0].1.len() > marked_look.len(), "the focus adds to the mark");
    assert_eq!(seen[1].1, marked_look, "the mark stays when the focus moves on");
}

#[test]
fn the_tiles_pictures_are_drawn_once_and_the_gallery_is_quiet_with_no_drawing() {
    let (mut w, _, _) = window_with_data([1400.0, 900.0]);
    open_gallery(&mut w);
    assert_eq!(w.state().data_graphic_pictures_kept(), 16);
    key(&mut w, Key::Escape, Modifiers::NONE);
    open_gallery(&mut w);
    assert_eq!(w.state().data_graphic_pictures_kept(), 16, "kept, not drawn again");
    let session = diacraft_engine::Session::new();
    let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
    let mut empty = crate::support::fast_window(app, [1400.0, 900.0]);
    empty.rest();
    run_command(&mut empty, "window.tab", json!({"tab": "Data"}));
    let control = empty.state().element("ribbon.Data.DataGraphicCalloutsGallery");
    assert!(control.is_none_or(|e| !e.enabled), "quiet with no drawing");
}
