
#[test]
fn a_set_is_due_after_its_minutes_and_never_when_it_has_none() {
    assert!(!is_due(0, None, 1_000));
    assert!(is_due(1, None, 1_000));
    assert!(!is_due(1, Some(1_000), 1_059));
    assert!(is_due(1, Some(1_000), 1_060));
    // A clock set back does not make it due.
    assert!(!is_due(1, Some(1_000), 0));
    assert!(!is_due(u32::MAX, Some(0), 1_000));
    assert!(!is_due(u32::MAX, Some(i64::MAX), i64::MIN));
}

#[test]
fn a_time_is_read_as_the_seconds_it_was_written_from() {
    assert_eq!(seconds_of("1970-01-01T00:00:00"), Some(0));
    assert_eq!(seconds_of("1970-01-02T00:00:01"), Some(86_401));
    assert_eq!(seconds_of("soon"), None);
    assert_eq!(seconds_of(""), None);
}

#[test]
fn the_session_forgets_its_tries_when_it_has_too_many_of_them() {
    let mut memory = FileMemory::default();
    for set in 0..u32::try_from(MAX_TRIES).unwrap() {
        memory.note_try(1, set, 5);
    }
    assert_eq!(memory.last_try(1, 0), Some(5));
    memory.note_try(2, 1, 9);
    assert_eq!(memory.last_try(1, 0), None);
    assert_eq!(memory.last_try(2, 1), Some(9));
}
