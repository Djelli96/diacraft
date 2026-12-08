//! The fuzz target's law (`crates/svg/fuzz/src/lib.rs`) on a fixed stream of inputs in every test run, so that the properties the target
//! holds are held without a fuzzer.

#[path = "../../fuzz/src/lib.rs"]
mod law;

/// A xorshift stream, the same every run.
struct Stream(u64);

impl Stream {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

#[test]
fn the_law_holds_on_four_thousand_recipes_and_their_cuts() {
    let mut s = Stream(0x5eed_c11b);
    for round in 0..4_000u32 {
        let len = (s.next() % 120) as usize;
        let mut data: Vec<u8> = (0..len).map(|_| s.next() as u8).collect();
        if let Some(first) = data.first_mut() {
            // Mostly recipes, some documents and bodies.
            *first = if round % 10 == 0 { (round % 2) as u8 } else { 2 };
        }
        law::check(&data);
    }
}

#[test]
fn the_law_holds_on_documents_made_of_pieces() {
    let pieces: [&[u8]; 6] = [
        b"<rect width=\"4\" height=\"4\"/>",
        b"<g transform=\"rotate(9)\">",
        b"</g>",
        b"<text y=\"3\">t</text>",
        b"<use href=\"#a\"/>",
        b"<g id=\"a\">",
    ];
    let mut s = Stream(77);
    for _ in 0..500 {
        let mut data = vec![1u8];
        for _ in 0..(s.next() % 9) {
            data.extend_from_slice(pieces.get((s.next() % 6) as usize).copied().unwrap_or_default());
        }
        law::check(&data);
    }
}
