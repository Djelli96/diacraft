//! A cut waiting for the system clipboard while the window takes another drawing.

use serde_json::json;

use super::clipboard_shapes::{Puts, blank, cutting, says, settle, shapes};
use crate::support::{Rest, TempDir};

/// The session a file is read into counts its drawings and copies from the start, so the waiting cut is told apart by the window's count of drawings and says that
/// another drawing is open, not that a newer copy took its place.
#[test]
fn a_cut_waiting_when_a_file_is_opened_says_that_another_drawing_is_open() {
    let dir = TempDir::new("clipboard-cut-then-open");
    let path = dir.file("saved.diacraft");
    let mut saved = blank();
    saved.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0})).unwrap();
    saved.execute("file.save_as", &json!({"path": path.to_str().unwrap()})).unwrap();
    let (mut a, desk, _) = cutting(Puts::Held);
    let ctx = a.ctx.clone();
    a.state_mut().open_path(&ctx, path);
    a.rest();
    assert_eq!(a.state().session().path().and_then(|p| p.file_name()).and_then(|n| n.to_str()), Some("saved.diacraft"), "the file was opened");
    desk.lock().unwrap().release_puts(&[true]);
    settle(&mut a);
    assert_eq!(shapes(&a), 1, "the cut takes nothing from the file that was opened");
    assert!(says(&a, "another drawing is open"), "{:?}", a.state().notice());
}
