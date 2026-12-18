//! The turns of the browser's hand-overs of a file (`files::Turns`): a save the window gave up on never finishes over a newer save of the same file.

use std::path::{Path, PathBuf};

use diacraft_browser::files::{MAX_HANDLES, Turns};

/// The window gave up on a save, the person saved the same file again and that save finished, and then other files were handed over until the file's turn was
/// forgotten: the late answer of the first save must still find it given up, or it writes the older drawing over the newer one.
#[test]
fn a_save_given_up_stays_given_up_after_a_newer_save_of_the_file_is_forgotten() {
    let plan = Path::new("/web/1/plan.diacraft");
    let mut turns = Turns::default();
    let first = turns.take(plan);
    turns.give_up(plan);
    let second = turns.take(plan);
    assert!(turns.holds(plan, second), "the save asked for again goes on");
    for n in 0..MAX_HANDLES {
        turns.take(&PathBuf::from(format!("/web/{}/export.png", 10 + n)));
    }
    assert!(!turns.holds(plan, first), "the save given up writes nothing, even once the file's newest turn is forgotten");
}
