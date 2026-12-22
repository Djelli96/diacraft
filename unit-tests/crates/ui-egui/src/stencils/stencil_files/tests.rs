
fn notes(n: usize) -> Vec<String> {
    (1..=n).map(|k| format!("Note {k}.")).collect()
}

#[test]
fn the_message_names_the_first_three_stencils_that_were_not_opened_again_and_counts_the_rest() {
    assert_eq!(notes_message(&[]), "");
    assert_eq!(notes_message(&notes(1)), "Note 1.");
    assert_eq!(notes_message(&notes(3)), "Note 1. Note 2. Note 3.", "three are named, and none is counted");
    assert_eq!(notes_message(&notes(4)), "Note 1. Note 2. Note 3. 1 more stencil was not opened again.");
    assert_eq!(notes_message(&notes(6)), "Note 1. Note 2. Note 3. 3 more stencils were not opened again.");
}

#[test]
fn a_stencil_that_did_not_open_again_is_told_by_the_kind_of_trouble_and_by_name() {
    let refused =
        EngineError::CannotOpen { cmd: "stencil.open".to_owned(), problem: diacraft_engine::OpenProblem::OutOfMemory, msg: "words".to_owned() };
    let other = EngineError::Failed { cmd: "stencil.open".to_owned(), msg: "this is a drawing, not a stencil".to_owned() };
    let words = not_opened_again("Plan.vsdx", &other);
    assert!(words.starts_with("The stencil Plan.vsdx was not opened again in the new drawing: ") && words.contains("not a stencil"), "{words}");
}

#[test]
fn a_stencil_chooser_that_fails_is_said_and_does_not_look_like_cancel() {
    use std::sync::Arc;

    let failing: FilePicker = Arc::new(|| panic!("the dialog could not be started"));
    let ctx = Context::default();
    let mut app = DiacraftApp::new(diacraft_engine::Session::new(), None).with_stencil_picker(failing);
    app.pick_stencil(&ctx);
    assert!(app.stencil_dialog_open(), "the chooser is running");
    for _ in 0..200 {
        app.advance_stencil_dialog(&ctx);
        if !app.stencil_dialog_open() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(!app.stencil_dialog_open(), "no dialog is left waiting");
    assert_eq!(app.notice(), Some("The file chooser closed."));
}
