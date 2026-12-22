//! The fuzz target's law (`crates/graphml/fuzz/src/lib.rs`), run on crafted files and on bytes made from a seed.

#[path = "../../fuzz/src/lib.rs"]
mod law;

/// Bytes that follow from `seed` alone.
fn bytes(seed: u64, count: usize) -> Vec<u8> {
    let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    (0..count)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 32) as u8
        })
        .collect()
}

#[test]
fn the_law_holds_for_bytes_made_from_seeds() {
    for seed in 0..6_000_u64 {
        law::exercise(&bytes(seed, 4 + usize::try_from(seed % 200).unwrap()));
    }
}

#[test]
fn the_law_holds_for_crafted_files_and_every_start_of_them() {
    for text in [
        "<graphml/>",
        "<graphml><graph/></graphml>",
        "<graphml><key id=\"k\" for=\"node\"><default>x</default></key><graph><node id=\"a\"><data key=\"k\">1</data></node><edge source=\"a\" target=\"a\"/></graph></graphml>",
        "<!DOCTYPE graphml [<!ENTITY a \"b\">]><graphml><graph><node id=\"&a;\"/></graph></graphml>",
        "\u{feff}<graphml><graph><node id=\"\u{e9}\"><graph><node id=\"b\"/></graph></node></graph></graphml>",
    ] {
        for at in 0..=text.len() {
            law::exercise(&text.as_bytes()[..at]);
        }
    }
}
