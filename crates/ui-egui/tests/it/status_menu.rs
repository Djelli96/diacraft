//! The Customize Status Bar menu: a right click anywhere on the status bar opens it, it lists
//! fifteen items in the order, each ticked while its part of the bar is shown and with its value at the right where R15 gives one, and a click on an
//! item shows or hides that part. The choice is one of the person's settings: it is no step of the drawing, and it outlives the window.
//!
//! Every window here keeps its settings in memory or in a scratch folder (`Location::Dir`, what `DIACRAFT_CONFIG_DIR` names for the program): nothing
//! reads or writes the real settings.

use std::path::Path;
use std::time::Duration;

use diacraft_engine::prefs::{Location, OpenOptions};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::prefs_host::{LocaleSource, Profile, WindowPrefs};
use diacraft_ui_egui::render_worker::bundled_drawer;
use eframe::App;
use egui::accesskit::{Role, Toggled};
use egui::{Event, Modifiers, PointerButton, Pos2, pos2};
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::{Value, json};

use crate::editing::{drag_tile_to, edit_window};
use crate::support::{Rest, TempDir, Window, click, drawing_window, move_to, run_command, window};

/// The menu's items in the order: the key the settings and `window.statusBar` use, the name the menu shows, and whether DiaCraft's bar has the part
/// (an item for a part it does not have is quiet, and is not ticked).
const ITEMS: [(&str, &str, bool); 15] = [
    ("page_number", "Page Number", true),
    ("width", "Width", true),
    ("height", "Height", true),
    ("length", "Length", false),
    ("angle", "Angle", true),
    ("language", "Language", true),
    ("macro_recording", "Macro Recording", true),
    ("permissions", "Permissions", false),
    ("upload_status", "Upload Status", false),
    ("view_shortcuts", "View Shortcuts", true),
    ("zoom", "Zoom", true),
    ("zoom_slider", "Zoom Slider", true),
    ("zoom_to_fit", "Zoom to Fit", true),
    ("pan_zoom_window", "Pan & Zoom Window", false),
    ("switch_windows", "Switch Windows", false),
];

const SIZE: [f32; 2] = [1280.0, 720.0];

/// A right click at `pos`, as a person gives it: the pointer comes, the button goes down and up.
fn right_click(w: &mut Window, pos: Pos2) {
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(Event::PointerButton { pos, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
}

/// A point of the status bar with nothing on it: half way along, in the middle of its height.
fn bar_point(w: &Window) -> Pos2 {
    let canvas = w.state().element("canvas").expect("the drawing area is drawn").rect;
    pos2(SIZE[0] / 2.0, canvas.bottom() + (SIZE[1] - canvas.bottom()) / 2.0 + 6.0)
}

/// Opens the menu with a right click on an empty part of the bar.
fn open_menu(w: &mut Window) {
    let at = bar_point(w);
    right_click(w, at);
    assert!(w.state().element("status.menu.page_number").is_some(), "a right click on the status bar opens Customize Status Bar");
}

/// Clicks the menu's item `key`.
fn choose(w: &mut Window, key: &str) {
    let at = w.state().element(&format!("status.menu.{key}")).unwrap_or_else(|| panic!("the menu has no item {key}")).rect.center();
    click(w, at);
    w.rest();
}

/// Whether the menu's item named `label` is ticked.
fn ticked(w: &Window, label: &str) -> bool {
    w.get_by_role_and_label(Role::CheckBox, label).accesskit_node().toggled() == Some(Toggled::True)
}

/// Whether the part of the bar the window notes as `name` is drawn.
fn drawn(w: &Window, name: &str) -> bool {
    w.state().element(name).is_some()
}

/// The words of the size the bar gives of the shape selected, as its label says them: the label that names a width, a height or an angle.
fn size_text(w: &Window) -> Option<String> {
    w.query_all(By::new().role(Role::Label))
        .filter_map(|n| n.accesskit_node().value())
        .find(|v| v.contains("Width:") || v.contains("Height:") || v.contains("Angle:"))
}

/// What the window's state says of the bar's items, in order: (key, shown).
fn state_items(w: &Window) -> Vec<(String, bool)> {
    let items = w.state().window_state()["statusBar"].as_array().cloned().unwrap_or_default();
    items.iter().map(|i| (i["item"].as_str().unwrap_or_default().to_owned(), i["shown"].as_bool().unwrap_or_default())).collect()
}

/// The drawing's revision, its undo steps and its unsaved mark.
fn drawing_marks(w: &Window) -> (u64, Option<usize>, Value) {
    (w.state().session().revision(), w.state().session().history().map(|h| h.undo_len()), w.state().window_state()["dirty"].clone())
}

/// A profile whose settings are in the folder `dir`, saved with no quiet period: the program's `DIACRAFT_CONFIG_DIR`.
fn folder_profile(dir: &Path) -> Profile<WindowPrefs> {
    let options = OpenOptions::new(Location::Dir(dir.to_path_buf())).locale(LocaleSource::Fixed(None)).debounce(Duration::ZERO);
    let (profile, report) = Profile::<WindowPrefs>::open_with(options);
    assert!(!report.has_problems(), "{report:?}");
    profile
}

/// A window on a new drawing whose settings are in the folder `dir`.
fn window_on(dir: &Path) -> Window {
    let session = diacraft_testkit::fixtures::landscape_session();
    let mut w = window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()).with_prefs(folder_profile(dir)), SIZE);
    w.rest();
    w
}

/// The rows of the open menu: each item is there, in the order from the top, ticked where its part is shown and quiet where the bar has no part.
fn assert_rows_in_order(w: &Window) {
    let mut last = f32::NEG_INFINITY;
    for (key, label, built) in ITEMS {
        let row = w.state().element(&format!("status.menu.{key}")).unwrap_or_else(|| panic!("no row for {label}"));
        assert!(row.rect.top() > last, "{label} is below the item before it");
        last = row.rect.top();
        assert_eq!(row.enabled, built, "{label}: quiet only where the bar has no such part");
        let node = w.get_by_role_and_label(Role::CheckBox, label);
        assert_eq!(node.accesskit_node().is_disabled(), !built, "{label}");
        assert_eq!(ticked(w, label), built, "{label}: a new window shows every part it has");
    }
}

/// The values at the right of the rows that have one, at 100%.
fn assert_values(w: &Window) {
    let values = [
        ("Page Number", Some("1 of 1".to_owned())),
        ("Language", Some("English (United States)".to_owned())),
        ("Macro Recording", Some("Not Recording".to_owned())),
        ("Permissions", Some("Off".to_owned())),
        ("Zoom", Some("100%".to_owned())),
        ("Width", None),
        ("Upload Status", None),
        ("Zoom Slider", None),
    ];
    for (label, value) in values {
        let node = w.get_by_role_and_label(Role::CheckBox, label);
        assert_eq!(node.accesskit_node().value(), value, "{label}");
    }
}

/// A right click on the bar opens Customize Status Bar with the fifteen items in the order, the values R15 shows, and on a new window every
/// part DiaCraft's bar has ticked.
#[test]
fn the_menu_lists_the_fifteen_items_in_order_with_their_states_on_a_new_window() {
    let mut w = drawing_window(SIZE);
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    assert!(!drawn(&w, "status.menu.page_number"), "the menu is closed until a right click");
    open_menu(&mut w);
    assert_rows_in_order(&w);
    assert_values(&w);
    let keys: Vec<String> = state_items(&w).into_iter().map(|(k, _)| k).collect();
    assert_eq!(keys, ITEMS.map(|(k, _, _)| k.to_owned()).to_vec(), "the window's state lists them in the same order");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The menu opens from a right click anywhere on the bar, a control too, and that click does nothing to the control.
#[test]
fn a_right_click_on_a_control_of_the_bar_opens_the_menu_and_leaves_the_control() {
    let mut w = drawing_window(SIZE);
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    let slider = w.state().element("status.zoom_slider").unwrap().rect;
    right_click(&mut w, slider.right_center() - egui::vec2(10.0, 0.0));
    assert!(drawn(&w, "status.menu.zoom_slider"), "a right click on the slider opens the menu");
    assert_eq!(w.state().window_state()["zoomPercent"], 100.0, "and does not set the zoom");
}

/// The menu opens inside the window, all fifteen rows on the screen, in a narrow window too; in a window too short for it, it starts on the screen and scrolls
/// (`menu_scroll::tall_menu`), its title and first rows in view.
#[test]
fn the_menu_fits_in_the_window() {
    for size in [SIZE, [640.0, 560.0], [640.0, 360.0]] {
        let mut w = drawing_window(size);
        right_click(&mut w, pos2(size[0] - 30.0, size[1] - 15.0));
        let screen = egui::Rect::from_min_size(Pos2::ZERO, size.into());
        let title = w.state().element("status.menu.title").unwrap_or_else(|| panic!("{size:?}: the menu is not open")).rect;
        assert!(screen.contains_rect(title), "{size:?}: the title at {title:?}");
        let short = size[1] < 400.0;
        for (key, label, _) in ITEMS {
            let row = w.state().element(&format!("status.menu.{key}")).unwrap_or_else(|| panic!("{size:?}: no row for {label}")).rect;
            if short {
                assert!(row.top() >= title.bottom() - 0.5, "{size:?}: {label} at {row:?} starts below the title");
            } else {
                assert!(screen.contains_rect(row), "{size:?}: {label} at {row:?}");
            }
        }
        if short {
            let first = w.state().element("status.menu.page_number").unwrap().rect;
            assert!(screen.contains_rect(first), "{size:?}: the first row is in view");
        }
    }
}

/// Clearing Zoom Slider hides the minus button, the slider and the plus button, the menu closes after the click (R15 did not try it, so
/// the menu does what menus do), and ticking it shows them again.
#[test]
fn clearing_zoom_slider_hides_the_slider_and_ticking_it_shows_it_again() {
    let mut w = drawing_window(SIZE);
    let parts = ["status.zoom_out", "status.zoom_slider", "status.zoom_in"];
    assert!(parts.iter().all(|p| drawn(&w, p)));
    open_menu(&mut w);
    choose(&mut w, "zoom_slider");
    assert!(!drawn(&w, "status.menu.zoom_slider"), "the menu closes after a click");
    for part in parts {
        assert!(!drawn(&w, part), "{part} is hidden with Zoom Slider cleared");
    }
    assert!(drawn(&w, "status.zoom_percent") && drawn(&w, "status.fit"), "the other parts stay");
    open_menu(&mut w);
    assert!(!ticked(&w, "Zoom Slider"));
    choose(&mut w, "zoom_slider");
    for part in parts {
        assert!(drawn(&w, part), "{part} is back with Zoom Slider ticked");
    }
    open_menu(&mut w);
    assert!(ticked(&w, "Zoom Slider"));
}

/// Each item that DiaCraft's bar has hides its own part and no other.
#[test]
fn each_item_hides_its_own_part() {
    let mut w = drawing_window(SIZE);
    let parts: [(&str, &[&str]); 7] = [
        ("page_number", &["status.page"]),
        ("language", &["status.language"]),
        ("macro_recording", &["status.macro"]),
        ("view_shortcuts", &["status.presentation", "status.view1", "status.view2"]),
        ("zoom", &["status.zoom_percent"]),
        ("zoom_slider", &["status.zoom_out", "status.zoom_slider", "status.zoom_in"]),
        ("zoom_to_fit", &["status.fit"]),
    ];
    let all: Vec<&str> = parts.iter().flat_map(|(_, p)| p.iter().copied()).collect();
    for (item, own) in parts {
        run_command(&mut w, "window.statusBar", json!({"item": item, "shown": false}));
        for part in &all {
            assert_eq!(drawn(&w, part), !own.contains(part), "{item} cleared: {part}");
        }
        run_command(&mut w, "window.statusBar", json!({"item": item, "shown": true}));
        assert!(all.iter().all(|p| drawn(&w, p)), "{item} ticked again");
    }
}

/// R4 under R15: Width, Height and Angle are three items; clearing one takes its words out of the size the bar gives, and clearing all three takes the size away.
#[test]
fn width_height_and_angle_are_three_items() {
    let mut w = edit_window(SIZE);
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    let words = |w: &Window| size_text(w);
    let before = words(&w).unwrap_or_else(|| panic!("one shape selected: its size is on the bar ({:?})", w.state().selection_summary()));
    assert!(before.contains("Width:") && before.contains("Height:") && before.contains("Angle:"), "{before}");
    run_command(&mut w, "window.statusBar", json!({"item": "height", "shown": false}));
    let after = words(&w).expect("Width and Angle stay");
    assert!(after.contains("Width:") && !after.contains("Height:") && after.contains("Angle:"), "{after}");
    run_command(&mut w, "window.statusBar", json!({"item": "width", "shown": false}));
    run_command(&mut w, "window.statusBar", json!({"item": "angle", "shown": false}));
    assert!(!drawn(&w, "status.selection"), "nothing of the size is left to show");
    for item in ["width", "height", "angle"] {
        run_command(&mut w, "window.statusBar", json!({"item": item}));
    }
    assert_eq!(words(&w).as_deref(), Some(before.as_str()), "without `shown` each is turned back on");
}

/// The choice is one of the person's settings: kept in `config.toml` of the settings folder when the window closes, and a new window on that folder shows the bar as it was left.
#[test]
fn the_choice_survives_a_restart_of_the_window() {
    let dir = TempDir::new("status-menu");
    {
        let mut w = window_on(dir.path());
        assert!(drawn(&w, "status.language"));
        open_menu(&mut w);
        choose(&mut w, "language");
        assert!(!drawn(&w, "status.language"), "Language cleared hides the language");
        w.state_mut().on_exit();
    }
    let text = std::fs::read_to_string(dir.file("config.toml")).expect("the settings were saved");
    assert!(text.contains("[interface.status_bar]") && text.contains("language = false"), "{text}");
    let mut w = window_on(dir.path());
    assert!(!drawn(&w, "status.language"), "the next window keeps it hidden");
    open_menu(&mut w);
    assert!(!ticked(&w, "Language"));
    assert!(ticked(&w, "Page Number") && ticked(&w, "Zoom Slider"), "and the others as they were");
}

/// The choice changes nothing in the drawing: no revision, no undo step, no unsaved mark, by the menu or by the command.
#[test]
fn a_choice_is_no_undo_step_and_no_unsaved_mark() {
    let mut w = drawing_window(SIZE);
    let before = drawing_marks(&w);
    open_menu(&mut w);
    choose(&mut w, "zoom");
    assert!(!drawn(&w, "status.zoom_percent"));
    run_command(&mut w, "window.statusBar", json!({"item": "Zoom", "shown": true}));
    assert!(drawn(&w, "status.zoom_percent"), "the command takes the item's name as the menu shows it too");
    assert_eq!(drawing_marks(&w), before, "a setting of the window is no step of the drawing");
}

/// `window.statusBar` refuses an item DiaCraft's bar has no part for, and a name that is no item, and changes nothing.
#[test]
fn the_command_refuses_items_the_bar_has_no_part_for() {
    let mut w = drawing_window(SIZE);
    let before = state_items(&w);
    for item in ["permissions", "Upload Status", "length", "pan_zoom_window", "Switch Windows", "ruler", ""] {
        assert!(w.state_mut().execute("window.statusBar", &json!({"item": item, "shown": true})).is_err(), "{item}");
    }
    assert!(w.state_mut().execute("window.statusBar", &json!({"item": "zoom", "shown": "no"})).is_err(), "`shown` is true or false");
    assert!(w.state_mut().execute("window.statusBar", &json!({})).is_err(), "`item` is needed");
    w.rest();
    assert_eq!(state_items(&w), before);
}

/// The bar's fit button is named Zoom to Fit, and a press fits the page to the window.
#[test]
fn the_fit_button_is_named_zoom_to_fit_and_fits_the_page() {
    let mut w = drawing_window(SIZE);
    run_command(&mut w, "view.zoom", json!({"percent": 400}));
    w.get_by_role_and_label(Role::Button, "Zoom to Fit").click();
    w.step();
    w.step();
    let area = w.state().element("canvas").unwrap().rect;
    assert!(area.contains_rect(w.state().canvas_report().page.unwrap()));
}

/// Pictures of the bar and its menu, written to the folder `STATUS_MENU_DUMP` names, for a person to look at: at 100% and 125% in each theme, in a wide and a
/// narrow window, the menu open, and the bar with Zoom Slider, Language and Height cleared and one shape selected. Not a test of anything.
#[test]
#[ignore = "writes pictures of the status bar and its menu to STATUS_MENU_DUMP, for a person to look at"]
fn a_look_at_the_status_menu() {
    use crate::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("STATUS_MENU_DUMP").expect("STATUS_MENU_DUMP names the folder to write to"));
    for (ppp, scale) in [(1.0_f32, "100"), (1.25, "125")] {
        for theme in ["light", "dark"] {
            for (size, width) in [(SIZE, "wide"), ([640.0, 420.0], "narrow")] {
                let textures = Textures::default();
                let session = diacraft_testkit::fixtures::landscape_session();
                let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
                let mut w = egui_kittest::Harness::builder()
                    .with_size(size)
                    .with_pixels_per_point(ppp)
                    .with_step_dt(1.0 / 60.0)
                    .renderer(textures.clone())
                    .build_eframe(|_| {
                        app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
                    });
                w.rest();
                run_command(&mut w, "window.theme", json!({ "theme": theme }));
                run_command(&mut w, "view.zoom", json!({"percent": 100}));
                let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{scale}-{theme}-{width}-{name}.png")), paint(w, &textures));
                let canvas = w.state().element("canvas").unwrap().rect;
                let at = pos2(size[0] * 0.6, canvas.bottom() + (size[1] - canvas.bottom()) / 2.0 + 6.0);
                right_click(&mut w, at);
                shot(&w, "menu");
                choose(&mut w, "zoom_slider");
                right_click(&mut w, at);
                choose(&mut w, "language");
                run_command(&mut w, "window.statusBar", json!({"item": "height", "shown": false}));
                if width == "wide" {
                    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
                }
                shot(&w, "cleared");
                right_click(&mut w, at);
                shot(&w, "menu-cleared");
            }
        }
    }
}
