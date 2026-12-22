
use super::is_braced_guid;

const BRACED: &str = "{{0F1E2D3C-4B5A-6978-8796-a5b4c3d2e1f0}}";

#[kani::proof]
#[kani::unwind(42)]
fn only_the_whole_braced_guid_of_a_text_is_one() {
    let (from, to): (usize, usize) = (kani::any(), kani::any());
    kani::assume(from <= to && to <= BRACED.len());
    let Some(text) = BRACED.get(from..to) else { return };
    assert_eq!(is_braced_guid(text), from == 1 && to == 39);
    kani::cover!((from == 1) & (to == 39), "the one in one pair");
    kani::cover!((from == 0) & (to == 38), "two braces at the start");
}
