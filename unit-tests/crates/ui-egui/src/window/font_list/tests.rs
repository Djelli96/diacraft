use super::*;

#[test]
fn the_list_is_sorted_without_regard_to_case_and_has_each_name_once() {
    let list = tidy(vec!["beta".into(), "Alpha".into(), "alpha".into(), "Alpha".into(), " ".into(), "Gamma".into()]);
    assert_eq!(list, ["Alpha", "alpha", "beta", "Gamma"]);
}

#[test]
fn the_systems_own_hidden_families_are_not_listed() {
    // What a Mac's scan begins with: macOS keeps names that begin with a full stop for its own use and shows them in no font menu.
    let list = tidy(vec![".ADT Slab Numeric".into(), ".Aqua Kana".into(), "Apple SD Gothic Neo".into(), ".SF NS".into(), "Helvetica".into()]);
    assert_eq!(list, ["Apple SD Gothic Neo", "Helvetica"]);
}

#[test]
fn the_scan_runs_on_a_thread_and_the_answer_is_taken_by_the_window() {
    let ctx = egui::Context::default();
    let (release, held) = channel::<()>();
    let held = std::sync::Mutex::new(held);
    let mut list = FontList::with_scan(Arc::new(move || {
        // Held until the test lets it go: the window's thread is not the one that waits.
        let _ = held.lock().map(|rx| rx.recv());
        vec!["Hack".to_owned(), "Ubuntu Light".to_owned()]
    }));
    assert!(list.families().is_none() && !list.scanning());
    list.start(&ctx);
    assert!(list.scanning() && list.families().is_none(), "the scan is going, and nothing waited for it");
    assert!(list.poll(&ctx));
    release.send(()).unwrap();
    for _ in 0..500 {
        if !list.poll(&ctx) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(4));
    }
    assert_eq!(list.families().unwrap().as_slice(), ["Hack", "Ubuntu Light"]);
    assert!(!list.scanning());
}
