use super::*;

/// An entry that ends restores what was there, so a command that runs a command is not left with none.
#[test]
fn entering_inside_an_entry_gives_the_outer_one_back() {
    let (outer, inner) = (KeptIndex::default(), KeptIndex::default());
    let ptr = |kept: &KeptIndex| Arc::as_ptr(&kept.0);
    let current = || CURRENT.with(|c| c.borrow().as_ref().map(Arc::as_ptr));
    assert_eq!(current(), None);
    let first = InUse::enter(&outer);
    assert_eq!(current(), Some(ptr(&outer)));
    {
        let _second = InUse::enter(&inner);
        assert_eq!(current(), Some(ptr(&inner)));
    }
    assert_eq!(current(), Some(ptr(&outer)));
    drop(first);
    assert_eq!(current(), None);
}
