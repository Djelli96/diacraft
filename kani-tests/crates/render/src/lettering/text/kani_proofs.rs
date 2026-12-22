//! Byte admission of run text, before its characters are formatted.
use super::take_run_prefix;

#[kani::proof]
#[kani::unwind(6)]
fn run_prefix_charges_the_longest_complete_utf8_prefix() {
    let raw: [u8; 4] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= raw.len());
    let Ok(body) = std::str::from_utf8(&raw[..len]) else { return };
    let available: usize = kani::any();
    let mut room = available;
    let (prefix, cut) = take_run_prefix(body, &mut room);
    let end = prefix.len();
    assert_eq!(prefix.as_ptr(), body.as_ptr());
    assert!(end <= body.len() && end <= available && body.is_char_boundary(end));
    assert_eq!(room, available - end);
    assert_eq!(cut, end < body.len());
    if cut {
        let next = body[end..].chars().next().unwrap();
        assert!(next.len_utf8() > room);
    }
    kani::cover!((body.is_empty()) & (!cut), "empty input");
    kani::cover!((len == 2) & (available == 2) & (end == 2) & (!body.is_char_boundary(1)), "two-byte scalar exactly fits");
    kani::cover!((len == 2) & (available == 1) & (end == 0) & (cut), "one byte cannot admit a two-byte scalar");
    kani::cover!((end > 0) & (cut), "complete first scalar before the cut");
    kani::cover!((available == usize::MAX) & (len == 4) & (!cut), "maximum allowance");
}
