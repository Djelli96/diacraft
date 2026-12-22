use diacraft_engine::Session;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
    let textures = Textures::default();
    let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer());
    let mut w = egui_kittest::Harness::builder()
        .with_size([1280.0, 900.0])
        .with_pixels_per_point(1.0)
        .with_step_dt(1.0 / 60.0)
        .renderer(textures.clone())
        .build_eframe(|_| {
            app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
        });
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    w.rest();
    (w, textures)
    let (session, list, _) = locked_list_session();
    let (mut w, textures) = window(session);
    run_command(&mut w, "edit.select", json!({"ids": [list]}));
    w.rest();
    save_png(&dir.join("4-a-list-locked-against-deletion-selected.png"), paint(&w, &textures));
    key(&mut w, Key::Delete, Modifiers::NONE);
    w.rest();
    save_png(&dir.join("5-delete-of-a-list-locked-against-deletion.png"), paint(&w, &textures));
    for cut in [false, true] {
        let (session, container, _, _) = container_with_a_locked_member_session(true);
        let (mut w, textures) = window(session);
        run_command(&mut w, "edit.select", json!({"ids": [container]}));
        w.rest();
        if !cut {
            save_png(&dir.join("6-a-container-with-a-locked-member-selected.png"), paint(&w, &textures));
        }
        press(&mut w, cut);
        w.rest();
        let name = if cut { "8-cut-of-the-container.png" } else { "7-delete-of-the-container.png" };
        save_png(&dir.join(name), paint(&w, &textures));
    }
    let (session, list, _) = list_session(false, &[1]);
    let (mut w, textures) = window(session);
    run_command(&mut w, "edit.select", json!({"ids": [list]}));
    w.rest();
    save_png(&dir.join("9-a-list-with-a-locked-item-selected.png"), paint(&w, &textures));
    key(&mut w, Key::Delete, Modifiers::NONE);
    w.rest();
    save_png(&dir.join("10-delete-of-a-list-with-a-locked-item.png"), paint(&w, &textures));
    let (session, frame, _, _) = flowchart_with_a_locked_lane_session();
    let (mut w, textures) = window(session);
    run_command(&mut w, "edit.select", json!({"ids": [frame]}));
    w.rest();
    save_png(&dir.join("11-a-flowchart-frame-with-a-locked-lane-selected.png"), paint(&w, &textures));
    key(&mut w, Key::Delete, Modifiers::NONE);
    w.rest();
    save_png(&dir.join("12-delete-of-a-flowchart-frame-with-a-locked-lane.png"), paint(&w, &textures));
    let (session, _, _, _) = flowchart_with_a_locked_lane_session();
    let (mut w, textures) = window(session);
    run_command(&mut w, "edit.selectAll", json!({}));
    w.rest();
    key(&mut w, Key::Delete, Modifiers::NONE);
    w.rest();
    save_png(&dir.join("13-select-all-then-delete.png"), paint(&w, &textures));
    let (session, _, list, _) = flowchart_session();
    let (mut w, textures) = window(session);
    run_command(&mut w, "edit.select", json!({"ids": [list]}));
    w.rest();
    save_png(&dir.join("14-a-list-of-lanes-selected.png"), paint(&w, &textures));
    key(&mut w, Key::Delete, Modifiers::NONE);
    w.rest();
    save_png(&dir.join("15-delete-of-a-list-of-lanes.png"), paint(&w, &textures));
    for (frame_selected, before, after) in [
        (false, "16-a-list-of-lanes-with-a-locked-shape-in-a-lane.png", "17-delete-of-that-list.png"),
        (true, "18-the-frame-selected.png", "19-delete-of-the-frame.png"),
    ] {
        let (session, frame, list, _, _) = flowchart_with_a_locked_shape_in_a_lane_session();
        let (mut w, textures) = window(session);
        run_command(&mut w, "edit.select", json!({"ids": [if frame_selected { frame } else { list }]}));
        w.rest();
        save_png(&dir.join(before), paint(&w, &textures));
        key(&mut w, Key::Delete, Modifiers::NONE);
        w.rest();
        save_png(&dir.join(after), paint(&w, &textures));
    }
    let (session, _, _, _, _) = flowchart_with_a_locked_shape_in_a_lane_session();
    let (mut w, textures) = window(session);
    run_command(&mut w, "edit.selectAll", json!({}));
    w.rest();
    key(&mut w, Key::Delete, Modifiers::NONE);
    w.rest();
    save_png(&dir.join("20-select-all-then-delete-with-a-locked-shape-in-a-lane.png"), paint(&w, &textures));
    let (session, frame, _, _, _) = flowchart_with_a_locked_lane_of_shapes_session();
    let (mut w, textures) = window(session);
    run_command(&mut w, "edit.select", json!({"ids": [frame]}));
    w.rest();
    save_png(&dir.join("21-a-frame-with-a-locked-lane-of-shapes-selected.png"), paint(&w, &textures));
    key(&mut w, Key::Delete, Modifiers::NONE);
    w.rest();
    save_png(&dir.join("22-delete-of-that-frame.png"), paint(&w, &textures));
    let (session, _, _, _, _) = flowchart_with_free_shapes_in_its_lanes_session();
    let (mut w, textures) = window(session);
    run_command(&mut w, "edit.selectAll", json!({}));
    w.rest();
    save_png(&dir.join("23-select-all-with-free-shapes-in-the-lanes.png"), paint(&w, &textures));
    key(&mut w, Key::Delete, Modifiers::NONE);
    w.rest();
    save_png(&dir.join("24-delete-of-that-selection.png"), paint(&w, &textures));
    let (session, frame, _, _, _) = flowchart_with_a_locked_lane_and_a_locked_shape_in_the_free_one_session();
    let (mut w, textures) = window(session);
    run_command(&mut w, "edit.select", json!({"ids": [frame]}));
    w.rest();
    save_png(&dir.join("25-a-frame-with-a-locked-lane-and-a-locked-rectangle-selected.png"), paint(&w, &textures));
    key(&mut w, Key::Delete, Modifiers::NONE);
    w.rest();
    save_png(&dir.join("26-delete-of-that-frame.png"), paint(&w, &textures));
    let (session, _, _, _, _) = flowchart_with_a_locked_lane_and_a_locked_shape_in_the_free_one_session();
    let (mut w, textures) = window(session);
    run_command(&mut w, "edit.selectAll", json!({}));
    w.rest();
    key(&mut w, Key::Delete, Modifiers::NONE);
    w.rest();
    save_png(&dir.join("27-select-all-then-delete-on-that-flowchart.png"), paint(&w, &textures));
    let (session, container, _, _) = class_in_a_container_session(&[0]);
    let (mut w, textures) = window(session);
    run_command(&mut w, "edit.select", json!({"ids": [container]}));
    w.rest();
    save_png(&dir.join("28-a-container-round-a-class-selected.png"), paint(&w, &textures));
    key(&mut w, Key::Delete, Modifiers::NONE);
    w.rest();
    save_png(&dir.join("29-delete-of-that-container.png"), paint(&w, &textures));
