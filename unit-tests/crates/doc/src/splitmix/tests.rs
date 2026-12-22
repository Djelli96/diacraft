use super::splitmix64;

#[test]
fn splitmix64_gives_the_published_outputs() {
    assert_eq!(splitmix64(0), 0xE220_A839_7B1D_CDAF, "the check of the function");
    assert_eq!(splitmix64(1), 0x910A_2DEC_8902_5CC1);
    assert_eq!(splitmix64(u64::MAX), 0xE4D9_7177_1B65_2C20, "the arithmetic wraps");
}
