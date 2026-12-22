use super::*;

fn dropped(n: u64) -> CommitReport {
    CommitReport { setf_dropped: n, ..CommitReport::default() }
}

/// The count is the edit's: commits add to it while the guard lives, a take gives it once, and a commit outside any edit leaves nothing behind for the next edit.
#[test]
fn the_calls_commits_drop_are_counted_for_the_edit_and_taken_once() {
    note(&dropped(5));
    let edit = EditSetf::enter();
    assert_eq!(edit.take(), 0, "a commit made before the edit began is not the edit's");
    note(&dropped(2));
    note(&dropped(0));
    note(&dropped(3));
    assert_eq!(edit.take(), 5);
    assert_eq!(edit.take(), 0, "each is said once");
    note(&dropped(1));
    drop(edit);
    assert_eq!(EditSetf::enter().take(), 0, "an edit that ended leaves nothing behind");
}

/// An edit inside another adds to the outer one's count and takes none, and its end leaves the outer one's count in place.
#[test]
fn an_edit_inside_another_leaves_the_count_to_the_outer_one() {
    let outer = EditSetf::enter();
    note(&dropped(4));
    {
        let inner = EditSetf::enter();
        note(&dropped(1));
        assert_eq!(inner.take(), 0);
    }
    assert_eq!(outer.take(), 5);
}

/// The count saturates and never wraps.
#[test]
fn the_count_does_not_wrap() {
    let edit = EditSetf::enter();
    note(&dropped(u64::MAX));
    note(&dropped(7));
    assert_eq!(edit.take(), u64::MAX);
}

#[test]
fn the_words_count_the_calls_and_name_the_caps() {
    assert_eq!(
        dropped_words(1),
        "1 SETF call was dropped: one edit makes at most 64 SETF writes and 16 rounds of them, so a SETF that sets itself off again stops there"
    );
    assert!(dropped_words(36).starts_with("36 SETF calls were dropped: "));
}
