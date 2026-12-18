//! The fuzz target's law (`crates/dot/fuzz/src/lib.rs`), run on crafted bytes and on bytes made from a seed.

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
    for seed in 0..3_000_u64 {
        let mut data = bytes(seed, 4 + usize::try_from(seed % 120).unwrap());
        // Most of the inputs are the words of the language.
        if seed % 3 != 0 {
            data.iter_mut().for_each(|byte| *byte %= 96);
        }
        law::exercise(&data);
    }
}

#[test]
fn the_law_holds_for_crafted_files() {
    for text in [
        "",
        "digraph",
        "digraph {",
        "digraph { a -> b }",
        "strict graph { a -- a -- b [label=\"\\E\"] }",
        "digraph { bb=\"0,0,9,9\" a [pos=\"1,1\" label=<<TABLE><TR><TD PORT=\"n\">x<BR/>y</TD></TR></TABLE>>] a:n -> a [pos=\"1,1 2,2 3,3 4,4\"] }",
        "graph { a [label=<<!--<!-- -->] }",
        "graph { a [label=<<a <b \"> <!-- c\" > >] }",
        "graph { graph [charset=latin1] \u{e9} }",
    ] {
        law::exercise(text.as_bytes());
        for at in 0..text.len() {
            law::exercise(&text.as_bytes()[..at]);
        }
    }
}
