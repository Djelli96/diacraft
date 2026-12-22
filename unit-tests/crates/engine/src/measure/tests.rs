use std::sync::mpsc::channel;
use std::time::Duration;

use super::*;

/// Runs `f` on a thread and waits at most ten seconds for it: a call that waits for a scan that is held back fails here, and does not hang
/// the run.
fn within<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let _ = tx.send(f());
    });
    rx.recv_timeout(Duration::from_secs(10)).ok()
}

/// The options carry the faces that were set, and none after they are taken back.
#[test]
fn the_options_of_a_commit_carry_the_faces_that_were_set() {
    assert!(eval_options().fonts.is_none() || measure_fonts().is_some(), "no faces unless something set them");
    let shared = Arc::new(FontDb::bundled());
    set_measure_fonts(Some(Arc::clone(&shared)));
    assert!(eval_options().fonts.is_some());
    assert!(Arc::ptr_eq(&measure_fonts().unwrap(), &shared), "the renderer's database and the commits' are one");
    assert!(Arc::ptr_eq(&renderer_fonts(), &shared), "and an export draws in it");
    set_measure_fonts(None);
    assert!(eval_options().fonts.is_none());
}

/// An application's startup on the command line shares one database with everything that measures or draws: [`use_system_fonts`] reads the
/// machine's faces, hands the database back and makes it the commits' and the exports'; [`use_bundled_fonts`] does the same with the
/// bundled faces alone, for a run that must give the same numbers on every machine.
#[test]
fn the_startup_shares_one_database_with_the_commits_and_the_exports() {
    let bundled = use_bundled_fonts();
    assert_eq!(bundled.face_count(), FontDb::bundled().face_count(), "nothing is read from the machine");
    assert!(Arc::ptr_eq(&measure_fonts().unwrap(), &bundled));
    assert!(Arc::ptr_eq(&renderer_fonts(), &bundled), "an export draws in the faces the commits measure in");
    let system = use_system_fonts();
    assert!(system.face_count() >= bundled.face_count(), "the machine's faces and the bundled ones");
    assert!(Arc::ptr_eq(&measure_fonts().unwrap(), &system));
    assert!(Arc::ptr_eq(&renderer_fonts(), &system));
    assert!(eval_options().fonts.is_some());
    set_measure_fonts(None);
}

/// A scan that is still going holds up only what needs the faces: the options of a commit are made at once, a holder that asks for the
/// faces waits and gets the scan's own database, and when the scan is done everything has the one database.
#[test]
fn a_scan_still_going_holds_up_only_what_asks_for_the_faces() {
    let (release, gate) = channel::<()>();
    let fonts = scan_fonts_with(move || {
        let _ = gate.recv();
        FontDb::empty()
    });
    assert!(!fonts.is_ready() && fonts.try_get().is_none(), "the scan is held back");
    assert!(within(|| eval_options().fonts.is_some()).expect("the options of a commit do not wait for the scan"));
    // Whoever asks for the faces waits for the scan.
    let (asked, answered) = channel();
    let waiter = std::thread::spawn(move || {
        let db = measure_fonts();
        let _ = asked.send(());
        db
    });
    assert!(answered.recv_timeout(Duration::from_millis(200)).is_err(), "asking for the faces waits for the scan");
    release.send(()).unwrap();
    let db = waiter.join().unwrap().unwrap();
    assert_eq!(db.face_count(), FontDb::empty().face_count(), "the scan's own database");
    assert!(fonts.is_ready() && Arc::ptr_eq(&fonts.get(), &db) && Arc::ptr_eq(&fonts.try_get().unwrap(), &db));
    assert!(Arc::ptr_eq(&renderer_fonts(), &db), "an export draws in it");
    set_measure_fonts(None);
}

/// A scan that panics (a font it cannot read) falls back to the bundled faces, and the commits, the exports and every holder have them.
#[test]
fn a_scan_that_panics_falls_back_to_the_bundled_faces() {
    let fonts = scan_fonts_with(|| panic!("a font the scan cannot read"));
    let db = fonts.get();
    assert_eq!(db.face_count(), FontDb::bundled().face_count());
    assert!(fonts.is_ready());
    assert!(Arc::ptr_eq(&measure_fonts().unwrap(), &db) && Arc::ptr_eq(&renderer_fonts(), &db));
    set_measure_fonts(None);
    // The same on the calling thread.
    let alone = found(|| panic!("again"));
    assert_eq!(alone.face_count(), FontDb::bundled().face_count());
}

/// Clones are holders of the same faces, and two scans are two sets of faces.
#[test]
fn a_clone_is_a_holder_of_the_same_faces() {
    let one = SharedFonts::ready(Arc::new(FontDb::bundled()));
    let two = one.clone();
    assert!(one.same_as(&two) && one.holders() == 2);
    let other = SharedFonts::ready(Arc::new(FontDb::bundled()));
    assert!(!one.same_as(&other));
    assert!(Arc::ptr_eq(&one.get(), &two.get()));
}
