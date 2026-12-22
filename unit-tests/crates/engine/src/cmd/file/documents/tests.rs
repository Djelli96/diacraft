use std::sync::Arc;

use diacraft_doc::Document;
use serde_json::{Value, json};

use crate::Session;
use crate::session::{SideKind, SideSpec, State};

fn session_with_stencil() -> Session {
    let mut s = Session::isolated();
    s.execute("file.new", &json!({})).unwrap();
    let spec = SideSpec {
        kind: SideKind::Stencil { id: "file-1".to_owned() },
        title: "Stencil1".to_owned(),
        state: State::fresh(Arc::new(Document::new_blank())),
    };
    s.add_side("test", spec).unwrap();
    s
}

/// The words `document.run` refuses `command` in the stencil with.
fn refused_in_stencil(s: &mut Session, command: &str, params: Value) -> String {
    let said = s.execute("document.run", &json!({"document": "stencil:file-1", "command": command, "params": params}));
    said.expect_err(command).to_string()
}

#[test]
fn a_stencil_is_saved_by_the_stencil_commands_and_file_save_says_so() {
    let mut s = session_with_stencil();
    for (command, params) in [("file.save", json!({})), ("file.save_as", json!({"path": "x.vssx"}))] {
        let said = refused_in_stencil(&mut s, command, params);
        assert!(said.contains("stencil.save") && said.contains("stencil.save_as"), "{command}: {said}");
    }
}

#[test]
fn a_stencil_has_no_page_to_show_and_the_page_commands_say_so() {
    let mut s = session_with_stencil();
    let commands = [
        ("page.add", json!({})),
        ("page.duplicate", json!({})),
        ("page.delete", json!({"id": 1})),
        ("page.move", json!({"id": 1, "to": 0})),
        ("page.background", json!({"background": null})),
    ];
    for (command, params) in commands {
        let said = refused_in_stencil(&mut s, command, params);
        assert!(said.contains("A stencil has no page to show"), "{command}: {said}");
    }
}

#[test]
fn the_drawings_own_save_and_pages_still_run_after_a_refusal_in_a_stencil() {
    let mut s = session_with_stencil();
    refused_in_stencil(&mut s, "page.add", json!({}));
    s.execute("page.add", &json!({})).unwrap();
    assert_eq!(s.document().map(|doc| doc.pages.len()), Some(2));
}
