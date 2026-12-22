//! Kani harnesses for the `UniqueID` of a master DiaCraft makes: the numbers of the five groups of [`guid_text`] ([`guid_groups`]).
//!
//! [`unique_id_for`] and [`renewed`] give [`guid_text`] two numbers made by a hash, which may be any two; the text of a number in hexadecimal (`format!`) is out of the
//! solver's reach, so the harness proves the groups for **every** two numbers, and the unit tests hold the text of a few.

use super::*;

/// [`guid_groups`], for **every** two numbers: each group fits the width [`guid_text`] writes it at (8, 4, 4, 4 and 12 hexadecimal digits), so the padding of
/// `{:0wX}` gives every group exactly its width; the third group starts with the version digit 4 and the fourth with a variant digit 8 to B; and the groups keep every one
/// of the 124 bits they are made of (the 60 highest of `hi` and the 62 lowest of `lo`), so two GUIDs alike came from the same bits.
#[kani::proof]
fn a_guid_of_any_bits_has_groups_of_its_widths_version_four_and_variant_eight_to_b_and_keeps_its_bits() {
    let (hi, lo): (u64, u64) = (kani::any(), kani::any());
    let [a, b, c, d, e] = guid_groups(hi, lo);
    assert!(a < 1 << 32 && b < 1 << 16 && c < 1 << 16 && d < 1 << 16 && e < 1 << 48);
    assert!((0x4000..=0x4FFF).contains(&c));
    assert!((0x8000..=0xBFFF).contains(&d));
    assert!(hi >> 4 == (a << 28) | (b << 12) | (c & 0x0FFF));
    assert!(lo & ((1 << 62) - 1) == ((d & 0x3FFF) << 48) | e);
    kani::cover!((c == 0x4FFF) & (d == 0xBFFF), "the highest version and variant groups");
    kani::cover!((a == 0) & (e == 0), "a GUID of zeros");
}
