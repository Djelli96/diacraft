
macro_rules! natural_room {
    ($name:ident, $k:expr, $most:literal) => {
        /// `natural_of` for a field of a picked heading and up to the given number of entries of picked sizes, at the given drawing units to the inch: the room is
        /// finite, at least as wide as the narrowest list and its margins, at least as high as the band and the margins, as wide as each entry and its margins, as
        /// high as each entry with the band and the margins, and for no entry as high as the empty list with the band and the margins.
        #[kani::proof]
        #[kani::unwind(5)]
        fn $name() {
            let k: f64 = $k;
            let need = Need { heading: pick(HEADINGS, k), entries: entries(0, $most, || (pick(WIDTHS, k), pick(HEIGHTS, k))) };
            let (width, height) = natural_of(&need, k);
            let (margin, band) = (MARGIN * k, BAND * k);
            assert!(width.is_finite() & height.is_finite(), "a finite room");
            assert!(width >= MIN_LIST * k + 2.0 * margin, "the narrowest list and its margins");
            assert!(height >= band + 2.0 * margin, "the band and the margins");
            for (wide, high) in &need.entries {
                assert!(width >= wide + 2.0 * margin, "an entry and its margins across");
                assert!(height >= band + 2.0 * margin + high, "an entry, the band and the margins up and down");
            }
            if need.entries.is_empty() {
                assert!(height == band + 2.0 * margin + EMPTY_LIST * k, "the empty list, the band and the margins");
            }
            kani::cover!(need.entries.len() == $most, "the most entries");
            kani::cover!(need.entries.is_empty(), "no entry");
            kani::cover!(need.heading - 2.0 * margin > MIN_LIST * k, "a heading wider than the narrowest list");
            kani::cover!(need.entries.iter().any(|e| e.0 > MIN_LIST * k), "an entry wider than the narrowest list");
        }
    };
}

natural_room!(a_fields_room_holds_its_narrowest_list_band_and_entries_at_1, 1.0, 3);
natural_room!(a_fields_room_holds_its_narrowest_list_band_and_entries_at_96, 96.0, 3);
natural_room!(a_fields_room_holds_its_narrowest_list_band_and_entries_at_25_4, 25.4, 3);

/// Widths and heights of an entry and widths of a heading, in inches.
const WIDTHS: [f64; 3] = [0.0, 0.703_125, 3.015_625];
const HEIGHTS: [f64; 3] = [0.0, 0.203_125, 1.015_625];
const HEADINGS: [f64; 2] = [0.0, 2.375];

/// One length of `list`, in inches, made drawing units at `k` to the inch, picked by a symbolic index.
fn pick<const N: usize>(list: [f64; N], k: f64) -> f64 {
    let mut units = list;
    for length in &mut units {
        *length *= k;
    }
    let at: usize = kani::any();
    kani::assume(at < N);
    units[at]
}

/// `least` to `most` (at most 3) entries, each of the size `size` gives.
fn entries(least: u8, most: u8, size: impl Fn() -> (f64, f64)) -> Vec<(f64, f64)> {
    let count: u8 = kani::any();
    kani::assume((least <= count) & (count <= most));
    let (a, b, c) = (size(), size(), size());
    match count {
        0 => Vec::new(),
        1 => vec![a],
        2 => vec![a, b],
        _ => vec![a, b, c],
    }
}
