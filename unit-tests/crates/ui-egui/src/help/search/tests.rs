use super::*;

use diacraft_engine::Session;

use crate::backstage::options_dialog::OptionsTab;

/// Commands the sweep of search rows leaves out: they end the window, ask for a file with the system's dialog, print, or reach the network.
const SWEEP_LEFT_OUT: [(&str, &str); 10] = [
    ("app.closeWindow", "ends the window"),
    ("app.feedback", "opens the feedback page in the browser"),
    ("file.export", "asks for a file with the system's save dialog"),
    ("file.print", "prints"),
    ("file.save", "asks for a file with the system's save dialog"),
    ("file.save_as", "asks for a file with the system's save dialog"),
    ("orgchart.import", "asks for a file with the system's open dialog"),
    ("print.start", "prints"),
    ("shapes.openStencil", "asks for a file with the system's open dialog"),
    ("window.insertPicture", "asks for a file with the system's open dialog"),
];

/// Commands the sweep knows answer with a parameter error when run from search, with why each is left as it is.
const SWEEP_KNOWN: [(&str, &str); 19] = [
    ("AutomaticResizeAlwaysFitToContents", "refuses when the selection holds no container"),
    ("AutomaticResizeExpandAsNeeded", "refuses when the selection holds no container"),
    ("AutomaticResizeNone", "refuses when the selection holds no container"),
    ("ContainerDisband", "refuses when the selection holds no container"),
    ("ContainerHeadingBottom", "refuses when the selection holds no container"),
    ("ContainerHeadingLeft", "refuses when the selection holds no container"),
    ("ContainerHeadingRight", "refuses when the selection holds no container"),
    ("ContainerHeadingTop", "refuses when the selection holds no container"),
    ("ContainerLock", "refuses when the selection holds no container"),
    ("ContainerRotateHeading", "refuses when the selection holds no container"),
    ("guide.delete", "needs a guide `id` or `ids`"),
    ("language.add_dictionary", "needs `aff` and `dic`, or `file`"),
    ("stencil.copy", "needs `masters`"),
    ("swimlane.insert", "refuses while the page has no swimlanes"),
    ("swimlane.insert_phase", "refuses while the page has no swimlanes"),
    ("window.calloutFields", "refuses while the selected shape is not a data callout"),
    ("window.colorsDialog", "needs a `target` colour"),
    ("window.sampleDetail", "needs a `sample` or `close: true`"),
    ("window.screentipStyle", "needs a `style`: the person chooses one on the General page of Options"),
];

/// A window on a new drawing with one rectangle selected.
fn app_with_rectangle() -> DiacraftApp {
    let mut app = DiacraftApp::new(Session::new(), None);
    app.execute("file.new", &json!({})).expect("a new drawing");
    let made = app.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 5.0})).expect("a rectangle");
    let id = u32::try_from(made["id"].as_u64().expect("the rectangle's id")).expect("a shape id");
    app.select(&[id]);
    assert_eq!(app.selection(), [id], "the rectangle is selected");
    app
}

#[test]
fn options_with_no_tab_opens_on_general_and_a_wrong_tab_is_refused_with_the_names() {
    let mut app = app_with_rectangle();
    let opened = app.execute("window.options", &json!({}));
    assert!(opened.is_ok(), "window.options with no parameters: {:?}", opened.err());
    assert_eq!(app.options_dialog_tab(), Some("General"), "the dialog opens on its first page");
    let refused = app.execute("window.options", &json!({"tab": "No Such Tab"})).unwrap_err().to_string();
    assert!(refused.contains("No Such Tab"), "the refusal names the tab: {refused}");
    for tab in OptionsTab::ALL {
        assert!(refused.contains(tab.name()), "the refusal lists {}: {refused}", tab.name());
    }
    assert_eq!(app.options_dialog_tab(), Some("General"), "the dialog stays on the page it had");
}

#[test]
fn every_command_run_from_search_accepts_no_parameters() {
    let ctx = Context::default();
    let mut swept: Vec<&str> = Vec::new();
    let mut wrong: Vec<String> = Vec::new();
    let mut known_failing: Vec<&str> = Vec::new();
    for (index, candidate) in candidates::all().iter().enumerate() {
        let id = candidate.id;
        if SWEEP_LEFT_OUT.iter().any(|(left, _)| *left == id) {
            continue;
        }
        let mut app = app_with_rectangle();
        let Some(row) = app.candidate_row(Some(&ctx), index) else { continue };
        if row.kind != RowKind::Command || !row.enabled {
            continue;
        }
        app.activate(&ctx, row, How::Click);
        swept.push(id);
        let said = app.notice().unwrap_or_default();
        if said.contains("missing") || said.contains("invalid parameters") {
            if SWEEP_KNOWN.iter().any(|(known, _)| *known == id) {
                known_failing.push(id);
            } else {
                wrong.push(format!("{id}: {said}"));
            }
        }
    }
    assert!(swept.contains(&"window.options"), "the sweep ran window.options: {swept:?}");
    assert!(swept.len() >= 100, "the sweep ran {} commands", swept.len());
    assert!(wrong.is_empty(), "commands that answer with a parameter error when run from search:\n{}", wrong.join("\n"));
    for (known, reason) in SWEEP_KNOWN {
        assert!(known_failing.contains(&known), "the known fault of `{known}` ({reason}) is gone");
    }
}

#[test]
fn the_recent_list_moves_an_id_to_the_front_and_keeps_five() {
    let mut list = Vec::new();
    for id in ["a", "b", "c", "d", "e", "f"] {
        push_recent(&mut list, id, MAX_RECENT_COMMANDS);
    }
    assert_eq!(list, ["f", "e", "d", "c", "b"]);
    push_recent(&mut list, "d", MAX_RECENT_COMMANDS);
    assert_eq!(list, ["d", "f", "e", "c", "b"], "no duplicate, the new one first");
}

#[test]
fn a_reason_starts_with_a_capital() {
    assert_eq!(capitalised("nothing is selected"), "Nothing is selected");
    assert_eq!(capitalised(""), "");
}
