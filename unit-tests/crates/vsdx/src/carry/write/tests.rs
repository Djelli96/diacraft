use super::*;

#[test]
fn a_part_is_too_large_from_one_byte_over_the_cap_of_a_part() {
    let cap = usize::try_from(MAX_PART_BYTES).unwrap();
    assert_eq!(cap, 256 << 20);
    assert!(!too_large(0) && !too_large(cap - 1) && !too_large(cap));
    assert!(too_large(cap + 1) && too_large(usize::MAX));
}

