//! What the ribbon's contextual tabs show of a drawing given on the command line (`diacraft FILE`). The window starts on a blank drawing and replaces it with the one the file
//! holds, read by a session of its own: the tabs read the new drawing, not the answer they had kept for the blank one.

use std::path::Path;
use std::time::{Duration, Instant};

use diacraft_engine::Session;
use diacraft_ui_egui::{DiacraftApp, start_session};
use serde_json::json;

use crate::support::{Rest, TempDir, Window, window};

const PEOPLE: &str = "Id,Reports To,Name,Title\nA,,Mina,Director\nB,A,Jae,Manager\nC,A,Lou,Analyst\n";

fn tabs(w: &Window) -> Vec<String> {
    diacraft_ui_egui::ribbon::spec::tab_names(w.state().tab_context()).iter().map(|s| (*s).to_owned()).collect()
}

/// The window of a start whose command line names `path`, once the file is open and the window is at rest.
fn opened_at_start(path: &Path) -> Window {
    let mut w = window(DiacraftApp::new(start_session(), None).opening_at_start(path), [1400.0, 900.0]);
    let started = Instant::now();
    while w.state().session().path() != Some(path) {
        assert!(started.elapsed() < Duration::from_secs(30), "the file was not opened in 30 s");
        w.step();
        std::thread::sleep(Duration::from_millis(5));
    }
    w.rest();
    w
}

#[test]
fn a_chart_opened_at_the_start_shows_the_org_chart_tab_with_nothing_selected() {
    let dir = TempDir::new("start-org");
    let people = dir.file("people.csv");
    std::fs::write(&people, PEOPLE).unwrap();
    let file = dir.file("chart.diacraft");
    let mut s = Session::isolated();
    s.execute("file.new", &json!({"units": "us"})).unwrap();
    s.execute(
        "orgchart.import",
        &json!({"path": people, "mapping": {"identifier": 0, "reports_to": 1, "name": 2, "title": 3, "properties": [2, 3]}}),
    )
    .unwrap();
    s.execute("orgchart.change_family", &json!({"family": "shaded", "layout": false})).unwrap();
    s.execute("file.save_as", &json!({"path": file})).unwrap();

    let w = opened_at_start(&file);
    assert!(tabs(&w).iter().any(|t| t == "Org Chart"), "a drawing that holds a chart has its tab: {:?}", tabs(&w));
    assert_eq!(w.state().window_state()["orgChart"]["present"], true);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_flowchart_opened_at_the_start_shows_its_tab_with_nothing_selected() {
    let dir = TempDir::new("start-lanes");
    let file = dir.file("lanes.diacraft");
    let mut s = Session::isolated();
    s.execute("file.new", &json!({"units": "us"})).unwrap();
    s.execute("swimlane.create", &json!({"x": 1.0, "y": 8.0, "length": 6.0, "thickness": 1.5, "lanes": 2, "phases": 2})).unwrap();
    s.execute("file.save_as", &json!({"path": file})).unwrap();

    let w = opened_at_start(&file);
    assert!(tabs(&w).iter().any(|t| t == "Cross-Functional Flowchart"), "a page that holds lanes has its tab: {:?}", tabs(&w));
    assert_eq!(w.state().ui_panics(), 0);
}
