use egui_kittest::kittest::Queryable;

#[test]
fn wizard_host_stop_keeps_listening_for_the_completed_result() {
    let mut existing = diacraft_engine::Session::new();
    existing.execute("file.new", &json!({"template":"basic_flowchart"})).unwrap();
    let mut app = DiacraftApp::new(existing, None);
    let mut setup = Setup::new(&app, "organization_chart_wizard", Units::Metric, None).unwrap();
    let progress = Arc::new(Progress::default());
    progress.report("Scanning a controlled source", true);
    let (send, done) = mpsc::channel();
    setup.job = Some(Job { progress: progress.clone(), revision: app.session.revision(), done, params: Arc::new(json!({})), waits: 0 });
    app.ui.new_page.wizard = Some(setup);
    let mut w = egui_kittest::Harness::builder().with_size([800.0, 600.0]).build_eframe(|_| app);
    w.step();
    w.get_by_label("Scanning a controlled source");
    w.get_by_label("Stop").click();
    w.step();
    w.step();
    assert!(progress.stop_requested() && !progress.cancelled());
    assert!(w.state().wizard_working());
    assert_eq!(w.state().session().stencils().open_builtins(), ["flowchart", "cross-functional"]);
    let ready = Prepared::create(json!({"template":"organization_chart_wizard","wizard":{"empty":true}}), progress).unwrap();
    assert!(send.send(Ok(ready)).is_ok());
    w.step();
    assert!(!w.state().wizard_working());
    let mut session = diacraft_engine::Session::new();
    session.execute("file.new", &json!({})).unwrap();
