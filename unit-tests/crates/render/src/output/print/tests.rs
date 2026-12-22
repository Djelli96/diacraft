use super::*;

#[test]
fn the_papers_are_upright_unique_and_letter_is_the_fallback() {
    let mut kinds: Vec<u32> = PAPERS.iter().map(|p| p.kind).collect();
    kinds.sort_unstable();
    kinds.dedup();
    assert_eq!(kinds.len(), PAPERS.len(), "a code is listed twice");
    for p in PAPERS {
        assert!(p.width > 0.0 && p.width <= p.height, "{} is not held upright", p.name);
    }
    assert_eq!(paper(DEFAULT_PAPER), Some(&LETTER), "the literal fallback is the table's Letter");
    assert!((paper(9).map(|p| p.width).unwrap_or(0.0) - 8.2677).abs() < 1.0e-3, "A4 is 210 mm");
}

#[test]
fn b4_jis_is_257_by_364_mm() {
    let b4 = paper(12);
    assert_eq!(b4.map(|p| p.name), Some("B4 (JIS)"));
    let (width, height) = b4.map(|p| (p.width, p.height)).unwrap_or((0.0, 0.0));
    assert!((width - 257.0 / 25.4).abs() < 1.0e-9, "B4 (JIS) is 257 mm across, not {width}");
    assert!((height - 364.0 / 25.4).abs() < 1.0e-9, "B4 (JIS) is 364 mm high, not {height}");
}

#[test]
fn a_page_takes_as_many_tiles_as_its_width_needs_and_float_noise_takes_none() {
