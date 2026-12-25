use super::*;
use crate::stencils::metrics;
use crate::stencils::render_agreement::every_builtin_master;
use crate::window::widgets::closed_outline::tests::{overshoot, reach};

/// Sample the tessellated stroke at a shoulder gap in a compact 34-point preview.
/// The scene's contour stays exact; only its acute preview joins change.
fn shoulder_alpha(separate: bool, dark: bool) -> f32 {
    let master = stencils::builtin().into_iter().flat_map(|s| s.masters).find(|m| m.id == "arrows.four-way").unwrap();
    let mut figure = stencils::figure_of(&master).unwrap();
    assert_eq!(figure.areas[0].0.len(), 25);
    assert!(figure.separate_strokes);
    figure.separate_strokes = separate;
    let ctx = egui::Context::default();
    ctx.set_visuals(if dark { egui::Visuals::dark() } else { egui::Visuals::light() });
    let art = Art::Outline(Arc::new(figure));
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        let ctx = ui.ctx();
        let painter = ctx.layer_painter(egui::LayerId::background());
        paint_art(&painter, Rect::from_min_size(pos2(0.0, 0.0), vec2(34.0, 34.0)), &art, &Tokens::get(ctx), true);
    });
    output.textures_delta.clear();
    let point = pos2(4.08 + 0.245 * 25.84, 4.08 + 0.245 * 25.84);
    let cross = |a: egui::Vec2, b: egui::Vec2| a.x * b.y - a.y * b.x;
    let mut alpha: f32 = 0.0;
    for primitive in ctx.tessellate(output.shapes, output.pixels_per_point) {
        let egui::epaint::Primitive::Mesh(mesh) = primitive.primitive else { continue };
        for indices in mesh.indices.as_chunks::<3>().0 {
            let (a, b, c) = (mesh.vertices[indices[0] as usize], mesh.vertices[indices[1] as usize], mesh.vertices[indices[2] as usize]);
            let det = cross(b.pos - a.pos, c.pos - a.pos);
            if det.abs() < 1e-6 {
                continue;
            }
            let v = cross(point - a.pos, c.pos - a.pos) / det;
            let w = cross(b.pos - a.pos, point - a.pos) / det;
            let u = 1.0 - v - w;
            if u >= 0.0 && v >= 0.0 && w >= 0.0 {
                alpha = alpha.max(u * f32::from(a.color.a()) + v * f32::from(b.color.a()) + w * f32::from(c.color.a()));
            }
        }
    }
    alpha
}

#[test]
fn four_way_preview_keeps_air_between_its_arrowhead_shoulders_in_both_themes() {
    for dark in [false, true] {
        let joined = shoulder_alpha(false, dark);
        let separate = shoulder_alpha(true, dark);
        assert!(joined > 64.0, "joined miters reproduce the cramped gap: {joined}");
        assert!(separate < 8.0, "separate contour edges leave the gap open: {separate}");
    }
}

/// How far the strokes of the tile of `master`, painted as a tile paints its picture, go beyond the boxes of their points widened by the width of their lines. `None` for a
/// master with no figure.
fn tile_overshoot(ctx: &egui::Context, master: &MasterInfo) -> Option<f32> {
    let art = Art::Outline(Arc::new(stencils::figure_of(master)?));
    let picture = Rect::from_min_size(pos2(0.0, 0.0), vec2(TILE_SIDE * FIGURE_SHARE, TILE_SIDE * FIGURE_SHARE));
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        let painter = ui.ctx().layer_painter(egui::LayerId::background());
        paint_art(&painter, picture, &art, &Tokens::get(ui.ctx()), true);
    });
    output.textures_delta.clear();
    Some(output.shapes.iter().map(|clipped| overshoot(&clipped.shape)).fold(0.0, f32::max))
}

#[test]
fn the_tile_of_the_moon_viewing_ceremony_has_no_spike_at_the_points_of_its_star() {
    let masters = every_builtin_master();
    let moon = masters.iter().find(|m| m.id == "icons-holidays.moon-viewing-ceremony").expect("the Holidays stencil has the moon");
    let out = tile_overshoot(&egui::Context::default(), moon).expect("its tile has a figure");
    assert!(out <= reach(icons::STENCIL_STROKE_WIDTH), "the moon's tile goes {out} points beyond the box of its lines");
}

#[test]
fn no_tile_of_a_built_in_master_goes_past_the_box_of_its_lines_at_a_sharp_point() {
    let masters = every_builtin_master();
    let limit = reach(icons::STENCIL_STROKE_WIDTH);
    let over = |part: &[MasterInfo]| {
        let ctx = egui::Context::default();
        let drawn: Vec<(String, f32)> = part.iter().filter_map(|m| Some((m.id.clone(), tile_overshoot(&ctx, m)?))).collect();
        (drawn.len(), drawn.into_iter().filter(|(_, out)| *out > limit).collect::<Vec<_>>())
    };
    // Each tile is read from a drop in a session of its own, so four threads share them.
    let results: Vec<(usize, Vec<(String, f32)>)> = std::thread::scope(|scope| {
        let parts: Vec<_> = masters.chunks(masters.len().div_ceil(4)).map(|part| scope.spawn(move || over(part))).collect();
        parts.into_iter().map(|part| part.join().expect("a thread drew its tiles")).collect()
    });
    let checked: usize = results.iter().map(|(n, _)| n).sum();
    let failed: Vec<String> = results.iter().flat_map(|(_, f)| f).map(|(id, out)| format!("{id}: {out:.2}")).collect();
    assert!(checked > 6_000, "{checked} tiles were drawn");
    assert!(failed.is_empty(), "{} of {checked} tiles go past the box of their lines:\n{}", failed.len(), failed.join("\n"));
}

/// How far, in points, the lines of the tile of `master`, painted as a tile paints its picture, reach beyond the box of the points they are drawn through, and how many points of
/// their mesh are more than two widths of the pen out. The mesh is made with no smooth edge, so it is the ink of the line itself.
fn ink_beyond_the_figure(master: &MasterInfo) -> (f32, usize) {
    let art = Art::Outline(Arc::new(stencils::figure_of(master).expect("the master has a figure")));
    let picture = Rect::from_min_size(pos2(0.0, 0.0), vec2(TILE_SIDE * FIGURE_SHARE, TILE_SIDE * FIGURE_SHARE));
    let ctx = egui::Context::default();
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        let painter = ui.ctx().layer_painter(egui::LayerId::background());
        paint_art(&painter, picture, &art, &Tokens::get(ui.ctx()), true);
    });
    output.textures_delta.clear();
    let mut paths = Vec::new();
    output.shapes.iter().for_each(|clipped| paths_in(&clipped.shape, &mut paths));
    let figure = Rect::from_points(&paths.iter().flat_map(|path| path.points.iter().copied()).collect::<Vec<_>>());
    let mut mesh = egui::Mesh::default();
    let options = egui::epaint::TessellationOptions { feathering: false, ..Default::default() };
    let mut tessellator = egui::epaint::Tessellator::new(1.0, options, [1, 1], Vec::new());
    paths.iter().for_each(|path| tessellator.tessellate_path(path, &mut mesh));
    let beyond = |at: egui::Pos2| {
        if !(at.x.is_finite() && at.y.is_finite()) {
            return f32::INFINITY;
        }
        (figure.min.x - at.x).max(at.x - figure.max.x).max(figure.min.y - at.y).max(at.y - figure.max.y).max(0.0)
    };
    let farthest = mesh.vertices.iter().map(|v| beyond(v.pos)).fold(0.0, f32::max);
    (farthest, mesh.vertices.iter().filter(|v| beyond(v.pos) > 2.0 * icons::STENCIL_STROKE_WIDTH + 0.01).count())
}

/// The paths that `shape` draws.
fn paths_in<'a>(shape: &'a egui::Shape, into: &mut Vec<&'a egui::epaint::PathShape>) {
    match shape {
        egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| paths_in(shape, into)),
        egui::Shape::Path(path) => into.push(path),
        _ => {}
    }
}

/// The Kubernetes icons that shot out the longest spikes, the Role first: their many short sides turn back on each other. Each stays within two widths of the pen of its figure.
#[test]
fn the_tiles_of_the_kubernetes_icons_keep_their_ink_by_their_figure() {
    let masters = every_builtin_master();
    let mut spiked = Vec::new();
    for key in ["role", "rb", "sc", "ns", "sts", "kubelet"] {
        let id = format!("kubernetes.{key}");
        let master = masters.iter().find(|m| m.id == id).unwrap_or_else(|| panic!("no master {id}"));
        let (farthest, outside) = ink_beyond_the_figure(master);
        println!(
            "{id}: {farthest:.2} points beyond its figure ({:.1} widths of the pen), {outside} mesh points past two widths",
            farthest / icons::STENCIL_STROKE_WIDTH
        );
        if outside > 0 {
            spiked.push(id);
        }
    }
    assert!(spiked.is_empty(), "lines go past two widths of the pen beyond their figure: {spiked:?}");
}

#[test]
fn the_tile_is_72_points_and_the_starting_width_fits_three_of_them() {
    assert_eq!(TILE_SIDE, 72.0);
    // The starting pane's gallery (its width less the margins) is three columns of the full side at both scales, and a pane of 96, 174, 252 and
    // 330 points shows one to four.
    for ppp in [1.0, 1.25] {
        assert_eq!(tile_grid(metrics::at(ppp).width - PAD * 2.0, 58), (72.0, 3), "{ppp}");
    }
    for (pane, columns) in [(96.0, 1), (174.0, 2), (252.0, 3), (330.0, 4)] {
        assert_eq!(tile_grid(pane - PAD * 2.0, 58), (72.0, columns), "{pane}");
        if columns > 1 {
            assert_eq!(tile_grid(pane - 1.0 - PAD * 2.0, 58), (72.0, columns - 1), "{pane} less one");
        }
    }
    // The figure keeps its share of the card: 43.2 of 72.
    assert!((TILE_SIDE * FIGURE_SHARE - 43.2).abs() < 1.0e-4);
}

#[test]
fn a_wider_gallery_makes_more_columns_of_the_same_side() {
    // Widths from the narrowest pane up, less the margins.
    for (usable, columns) in [(96.0, 1), (149.0, 1), (150.0, 2), (227.0, 2), (228.0, 3), (305.0, 3), (306.0, 4), (336.0, 4)] {
        assert_eq!(tile_grid(usable, 58), (72.0, columns), "{usable} points wide");
    }
    // Never more columns than tiles, and at least one.
    assert_eq!(tile_grid(336.0, 3), (72.0, 3));
    assert_eq!(tile_grid(336.0, 0), (72.0, 1));
}

#[test]
fn a_surface_narrower_than_a_tile_makes_one_column_of_a_square_that_fits() {
    assert_eq!(tile_grid(40.0, 5), (40.0, 1));
    assert_eq!(tile_grid(0.5, 5), (0.5, 1));
}

fn master(id: &str, name: &str, home: Option<(&str, &str)>) -> MasterInfo {
    MasterInfo {
        id: id.into(),
        name: name.into(),
        width: 1.0,
        height: 1.0,
        one_d: false,
        autoconnect: true,
        part: false,
        report: false,
        stencil: None,
        member_of: None,
        icon: false,
        home: home.map(|(id, name)| stencils::Home { id: id.into(), name: name.into() }),
        ends: None,
        prompt: None,
        pattern: None,
    }
}

fn stencil(kind: Kind, masters: Vec<MasterInfo>, quick: usize, customized: bool) -> StencilInfo {
    StencilInfo {
        id: "s".into(),
        name: "S".into(),
        builtin: true,
        category: None,
        folders: Vec::new(),
        also: Vec::new(),
        masters,
        patterns: Vec::new(),
        kind,
        quick,
        customized,
    }
}

fn names<'a>(section: &Section<'a>) -> Vec<&'a str> {
    section.masters.iter().map(|m| m.name.as_str()).collect()
}

#[test]
fn a_stencil_is_laid_out_as_its_quick_shapes_a_divider_and_the_rest() {
    let s = stencil(Kind::Normal, vec![master("a", "Alpha", None), master("b", "Beta", None), master("c", "Gamma", None)], 2, true);
    let parts = sections(&s, "");
    assert_eq!(parts.len(), 2);
    assert_eq!((names(&parts[0]), parts[0].quick, parts[0].divider, parts[0].hint), (vec!["Alpha", "Beta"], true, false, None));
    assert_eq!((names(&parts[1]), parts[1].quick, parts[1].divider), (vec!["Gamma"], false, true), "the divider stands above the rest");
    // No Quick Shape: no group, no divider.
    let plain = stencil(Kind::Normal, s.masters.clone(), 0, false);
    let none = sections(&plain, "");
    assert_eq!(none.len(), 1);
    assert!(!none[0].divider && !none[0].quick);
    // A group the drawing emptied shows its hint above the divider; the hint is not shown while the filter narrows the names.
    let empty_group = stencil(Kind::Normal, s.masters.clone(), 0, true);
    let emptied = sections(&empty_group, "");
    assert_eq!((emptied[0].hint, emptied[0].masters.len(), emptied[1].divider), (Some("Drop Quick Shapes here"), 0, true));
    assert_eq!(sections(&empty_group, "gam")[0].hint, None);
    // Every master a group holds: no rest, no divider.
    let full = stencil(Kind::Normal, s.masters.clone(), 3, true);
    assert_eq!(sections(&full, "").len(), 1);
    // The filter narrows each part, and drops a part that has nothing left.
    let filtered = sections(&s, "gam");
    assert_eq!(filtered.len(), 1);
    assert_eq!((names(&filtered[0]), filtered[0].divider), (vec!["Gamma"], false), "a divider between nothing and the rest is not drawn");
    // A stencil file with no group set has an empty one, with its hint.
    let mut file = stencil(Kind::Normal, s.masters.clone(), 0, false);
    file.builtin = false;
    let parts = sections(&file, "");
    assert_eq!((parts[0].hint, parts[0].masters.len(), parts[1].divider), (Some("Drop Quick Shapes here"), 0, true));
    // A group longer than the list is a group of the list.
    let long = stencil(Kind::Normal, s.masters.clone(), 99, true);
    assert_eq!(sections(&long, "").len(), 1);
}

#[test]
fn the_gathering_stencils_are_a_run_for_each_stencil_headed_by_its_name() {
    let masters = vec![
        master("a", "Alpha", Some(("x", "Stencil X"))),
        master("b", "Beta", Some(("x", "Stencil X"))),
        master("c", "Gamma", Some(("y", "Stencil Y"))),
        master("d", "Delta", Some(("x", "Stencil X"))),
    ];
    let found = stencil(Kind::Search, masters.clone(), 0, false);
    let parts = sections(&found, "");
    let heads: Vec<Option<&str>> = parts.iter().map(|p| p.heading).collect();
    assert_eq!(heads, [Some("Stencil X"), Some("Stencil Y"), Some("Stencil X")], "a run for each stretch of one stencil, in order");
    // The Quick Shapes stencil names the groups when there are several stencils, and not when there is one.
    let quick = stencil(Kind::Quick, masters, 0, false);
    assert!(sections(&quick, "").iter().all(|p| p.heading.is_some()));
    let narrowed = sections(&quick, "gam");
    assert_eq!((narrowed.len(), narrowed[0].heading), (1, Some("Stencil Y")), "the filter leaves the group that has a match, still named");
    let one = stencil(Kind::Quick, vec![master("a", "Alpha", Some(("x", "Stencil X")))], 0, false);
    assert_eq!(sections(&one, "")[0].heading, None);
    // No Quick Shapes at all: no run, and the gallery says there are none.
    let empty = stencil(Kind::Quick, vec![], 0, false);
    assert!(sections(&empty, "").is_empty());
    // The results of a search with nothing found are no run.
    let nothing = stencil(Kind::Search, vec![], 0, false);
    assert!(sections(&nothing, "").is_empty());
}

#[test]
fn a_heading_of_the_search_results_shows_four_then_all() {
    assert_eq!([0_u8, 1, 2, 200].map(|presses| shown_of(30, presses)), [4, 30, 30, 30]);
    assert_eq!([0_u8, 1].map(|presses| shown_of(3, presses)), [3, 3]);
    let masters: Vec<MasterInfo> = (1..=30)
        .map(|n| master(&n.to_string(), &format!("Gadget {n}"), Some(("g", "Gadgets"))))
        .chain((1..=4).map(|n| master(&format!("w{n}"), &format!("Widget {n}"), Some(("w", "Widgets")))))
        .collect();
    let found = stencil(Kind::Search, masters, 0, false);
    let mut presses = stencils::Presses::new();
    for (times, shown, more) in [(0, 4, Some("g")), (1, 30, None), (2, 30, None)] {
        presses.insert("g".to_owned(), times);
        let mut parts = sections(&found, "");
        fold_results(&mut parts, &presses);
        assert_eq!((parts[0].masters.len(), parts[0].more), (shown, more), "{times} presses");
        assert_eq!(names(&parts[0])[..4], ["Gadget 1", "Gadget 2", "Gadget 3", "Gadget 4"], "the first four keep their places");
        assert_eq!((parts[1].masters.len(), parts[1].more), (4, None), "a heading of four has no More results");
    }
}
