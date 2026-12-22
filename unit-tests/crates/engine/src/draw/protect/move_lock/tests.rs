use super::*;

const BOTH: MoveLock = MoveLock { x: true, y: true };
const X: MoveLock = MoveLock { x: true, y: false };
const Y: MoveLock = MoveLock { x: false, y: true };

/// A lock takes its axis out of the distance, and says it held only an axis the move asked for.
#[test]
fn a_lock_takes_out_its_axis_and_says_so_only_where_the_move_asked_for_it() {
    assert_eq!(MoveLock::NONE.hold((1.0, 2.0)), ((1.0, 2.0), MoveLock::NONE));
    assert_eq!(X.hold((1.0, 2.0)), ((0.0, 2.0), X));
    assert_eq!(Y.hold((1.0, 2.0)), ((1.0, 0.0), Y));
    assert_eq!(BOTH.hold((1.0, 2.0)), ((0.0, 0.0), BOTH));
    assert_eq!(X.hold((0.0, 2.0)), ((0.0, 2.0), MoveLock::NONE), "an arrow up is not held by LockMoveX");
    assert_eq!(BOTH.hold((-3.0, 0.0)), ((0.0, 0.0), X));
}

/// The words name the shape, the axes and what it did; several shapes are named five at most and the rest counted.
#[test]
fn the_words_name_the_shape_its_axes_and_what_it_did() {
    let one = |axes, stayed| held_words(&[Held { id: 4, name: "Sheet.4".to_owned(), axes, stayed }]).unwrap();
    assert_eq!(one(X, false), "Sheet.4 is locked against moving left and right, so it moved up or down only");
    assert_eq!(one(Y, false), "Sheet.4 is locked against moving up and down, so it moved left or right only");
    assert_eq!(one(X, true), "Sheet.4 is locked against moving left and right, so it was left where it was");
    assert_eq!(one(BOTH, true), "Sheet.4 is locked against moving in any direction, so it was left where it was");
    assert_eq!(held_words(&[]), None);
    let many: Vec<Held> = (1..=7).map(|id| Held { id, name: format!("Sheet.{id}"), axes: X, stayed: true }).collect();
    let words = held_words(&many).unwrap();
    assert!(words.starts_with("7 shapes are locked against moving"), "{words}");
    assert!(words.contains("Sheet.5 (left and right), and 2 more") && !words.contains("Sheet.6"), "{words}");
}
