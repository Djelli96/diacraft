use super::*;

#[test]
fn a_stream_is_the_same_on_every_run_and_a_case_has_a_stream_of_its_own() {
    let mut a = Rng::new(7);
    let mut b = Rng::new(7);
    assert_eq!((0..8).map(|_| a.word()).collect::<Vec<_>>(), (0..8).map(|_| b.word()).collect::<Vec<_>>());
    assert_eq!(Rng::new(0).word(), 0xE220_A839_7B1D_CDAF, "the first word of SplitMix64 from 0, a published value");
    let first = |case| Rng::for_case(1, "vsdx", case).word();
    assert_ne!(first(0), first(1));
    assert_ne!(Rng::for_case(1, "vsdx", 5).word(), Rng::for_case(1, "odg", 5).word());
    assert_eq!(first(3), first(3));
}

#[test]
fn below_and_between_stay_in_their_ranges_and_an_empty_range_is_its_start() {
    let mut r = Rng::new(3);
    for _ in 0..1000 {
        assert!(r.below(7) < 7);
        assert!((5..=9).contains(&r.between(5, 9)));
    }
    assert_eq!((r.below(0), r.between(4, 4), r.between(9, 2)), (0, 4, 9));
    assert!(r.pick::<u8>(&[]).is_none());
}

#[test]
fn a_size_is_a_modest_one_unless_the_stream_is_asked_for_the_heavy_ones() {
    let mut modest = Rng::new(5);
    assert!((0..200).all(|_| matches!(modest.size(&[1, 2], &[1000]), 1 | 2)));
    let mut heavy = Rng::new(5).big(true);
    let sizes: Vec<usize> = (0..200).map(|_| heavy.size(&[1, 2], &[1000])).collect();
    assert!(sizes.contains(&1000) && sizes.contains(&1) && sizes.iter().all(|s| matches!(s, 1 | 2 | 1000)));
    assert_eq!(Rng::new(1).size(&[], &[7]), 0, "no modest size and no heavy ones asked for: nothing");
}
