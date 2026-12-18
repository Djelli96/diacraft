use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;
use crate::render_worker::Drawer;

/// A drawer that counts the times it was made, so that a test sees which request got it.
fn counting(made: &Arc<AtomicUsize>) -> MakeDrawer {
    let made = Arc::clone(made);
    Box::new(move || {
        made.fetch_add(1, Ordering::SeqCst);
        bundled_drawer()()
    })
}

#[test]
fn a_given_drawer_serves_the_first_request_and_the_bundled_faces_the_others() {
    let made = Arc::new(AtomicUsize::new(0));
    let source = PictureSource::given(counting(&made), true);
    let _first: Box<dyn Drawer> = source.make()();
    assert_eq!(made.load(Ordering::SeqCst), 1, "the first request has the drawer that was given");
    let _second: Box<dyn Drawer> = source.make()();
    let _third: Box<dyn Drawer> = source.make()();
    assert_eq!(made.load(Ordering::SeqCst), 1, "the others have the bundled faces, and the given drawer is not made again");
    assert!(source.is_inline());
}

#[test]
fn a_custom_source_makes_a_drawer_for_each_request() {
    let made = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&made);
    let source = PictureSource::custom(move || counting(&counter), false);
    for wanted in 1..=3 {
        let _drawer: Box<dyn Drawer> = source.make()();
        assert_eq!(made.load(Ordering::SeqCst), wanted);
    }
    assert!(!source.is_inline());
}
