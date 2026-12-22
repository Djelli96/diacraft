use super::*;

#[test]
fn each_list_of_the_tab_goes_to_its_codes_and_words_and_back() {
    for code in 0..=3_u8 {
        let separate = Separate::of(f64::from(code));
        let overlap = Overlap::of(f64::from(code));
        assert_eq!((separate.code(), overlap.code()), (code, code));
    }
    let words: Vec<&str> = (0..=3).map(|c| Separate::of(f64::from(c)).word()).collect();
    assert_eq!(words, ["unrelated", "all", "none", "by_style"]);
    let words: Vec<&str> = (0..=3).map(|c| Overlap::of(f64::from(c)).word()).collect();
    assert_eq!(words, ["by_style", "all", "none", "related"]);
    // Outside 0 to 3 is the root's 0.
    for odd in [4.0, 7.0, 255.0, -1.0, 1.5, f64::NAN, f64::INFINITY, 1.0e300] {
        assert_eq!((Separate::of(odd), Overlap::of(odd)), (Separate::Unrelated, Overlap::ByStyle), "{odd}");
    }
    // 0 and 1 are straight, 2 is curved, and the tab writes 1 and 2.
    assert_eq!(
        [0.0, 1.0, 2.0, 3.0, 9.0].map(Appearance::of),
        [Appearance::Straight, Appearance::Straight, Appearance::Curved, Appearance::Straight, Appearance::Straight]
    );
    assert_eq!((Appearance::Straight.code(), Appearance::Curved.code()), (1, 2));
}
