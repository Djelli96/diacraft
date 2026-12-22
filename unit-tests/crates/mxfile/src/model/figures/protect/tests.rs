use crate::Reading;
use crate::style::{CellKind, StyleCache};

use super::*;

fn locks_of(text: &str) -> Vec<&'static str> {
    let limits = crate::Limits::default();
    let mut reading = Reading::new(&limits);
    StyleCache::new().resolve(Some(text), CellKind::Shape, &mut reading).map(|s| locks(&s)).unwrap_or_default()
}

#[test]
fn each_key_has_its_locks_and_a_free_shape_has_none() {
    assert!(locks_of("").is_empty());
    assert_eq!(locks_of("movable=0"), ["LockMoveX", "LockMoveY"]);
    assert_eq!(locks_of("resizable=0;rotatable=0"), ["LockWidth", "LockHeight", "LockRotate"]);
    assert_eq!(locks_of("locked=1").len(), 8);
    assert!(locks_of("cloneable=0;bendable=0").is_empty());
    assert!(locks_of("locked=0").is_empty());
}

#[test]
fn a_fixed_aspect_is_a_lock_of_the_aspect() {
    assert_eq!(locks_of("aspect=fixed"), ["LockAspect"]);
    assert_eq!(locks_of("movable=0;aspect=fixed"), ["LockMoveX", "LockMoveY", "LockAspect"]);
    assert!(locks_of("aspect=variable").is_empty());
    assert!(!locks_of("locked=1").contains(&"LockAspect"), "`locked` is the five keys and the selection");
}
