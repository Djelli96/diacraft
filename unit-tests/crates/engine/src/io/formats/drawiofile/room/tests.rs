use super::*;
use diacraft_doc::Shape;

#[test]
fn a_scratch_claim_never_wraps_or_exceeds_the_import_allowance() {
    assert_eq!(scratch_room(0, 0, 0), Some((0, 0)));
    assert_eq!(scratch_room(9, 5, 4), Some((9, 0)));
    assert_eq!(scratch_room(8, 5, 4), None);
    assert_eq!(scratch_room(u64::MAX, u64::MAX - 1, 1), Some((u64::MAX, 0)));
    assert_eq!(scratch_room(u64::MAX, u64::MAX, 1), None);
}

#[test]
fn a_route_snapshot_pays_only_for_allocations_distinct_from_the_current_model() {
    let original = Document::new_blank();
    let mut changed = original.clone();
    crate::draw::page_mut(&mut changed, 1).unwrap().push_shape(Arc::new(Shape::new(3)));
    let both = held_bytes_of([&original, &changed], u64::MAX);
    let only_changed = held_bytes_of([&changed], u64::MAX);
    assert!(both > only_changed);
    let room = Room::new(&original, both + 8).unwrap();
    room.enter(|| {
        let before = snapshot(&original);
        let nested = snapshot(&original);
        observe(&changed).unwrap();
        assert!(room.try_hold(8));
        assert!(!room.try_hold(1));
        drop(nested);
        assert!(!room.try_hold(1), "the original version is still in use");
        drop(before);
        assert!(room.try_hold(both - only_changed), "the old version's allocations are available");
        assert!(!room.try_hold(1));
        room.release(8 + both - only_changed);
        assert!(room.try_hold(1), "a failed charge consumed nothing");
        room.release(1);
    });
    assert!(!room.accepted(&changed), "a hard shortfall refuses this import even after its transient scratch is released");
}
