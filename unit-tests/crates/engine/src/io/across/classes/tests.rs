#[test]
fn a_class_past_the_bits_of_the_set_is_never_put_in_or_found() {
    let mut set = Classes::default();
    for class in [32, 64, usize::MAX / 2, usize::MAX] {
        set.add(class);
        assert!(!set.has(class), "{class}");
    }
