//!
//! Called: `item_number`, `point`, `colour_row_parts`, `suffix_number`, `style_in`, `fitting`, `up_to(&str, &str) -> Option<(&str, &str)>`,
//! `operand_order(Option<&Operand>, Option<&Operand>) -> Ordering`, `Operand`'s fields, `Horizontal::value`, `Vertical::value` and [`MAX_NUMBER`].

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};


macro_rules! up_to_rejoins {
    ($name:ident, $stop:literal, $text:expr, $unwind:literal) => {
        #[kani::proof]
        #[kani::unwind($unwind)]
        fn $name() {
            let text: &str = $text;
            let (from, to): (usize, usize) = (kani::any(), kani::any());
            kani::assume(from <= to && to <= text.len());
            let Some(rest) = text.get(from..to) else { return };
            let stop: &str = $stop;
            let at = |i: usize| rest.as_bytes().get(i..).is_some_and(|tail| tail.starts_with(stop.as_bytes()));
            match up_to(rest, stop) {
                Some((before, after)) => {
                    // The text is the part before, the stop and the part after, and the stop is the first in it.
                    assert_eq!(before.as_ptr(), rest.as_ptr());
                    assert_eq!(after.as_ptr() as usize + after.len(), rest.as_ptr() as usize + rest.len());
                    assert_eq!(before.len() + stop.len() + after.len(), rest.len());
                    assert!(at(before.len()));
                    for i in 0..before.len() {
                        assert!(!at(i));
                    }
                    kani::cover!(before.is_empty() & !after.is_empty(), "the stop at the start");
                    kani::cover!(after.is_empty() & !before.is_empty(), "the stop at the end");
                }
                None => {
                    for i in 0..rest.len() {
                        assert!(!at(i));
                    }
                    kani::cover!(rest.len() > 2, "a text without the stop");
                }
            }
        }
    };
}

// The stops of three and four characters, over the whole of `COLOUR_TEXT`, ran past 600 s: shorter texts, each with a part of the stop before the stop.
up_to_rejoins!(a_text_is_rejoined_round_its_first_comma_in_quotes, "','", "'','x','", 10);
up_to_rejoins!(a_text_is_rejoined_round_the_first_end_of_a_part, "',u)", "',u',u)x", 10);

/// What [`any_decimal`] gave at its first and second call: whether a number, and its bits.
static GIVEN: [AtomicBool; 2] = [AtomicBool::new(false), AtomicBool::new(false)];
static BITS: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];
static CALLS: AtomicU64 = AtomicU64::new(0);

/// Names at the limits of the item numbers, and the number each names.
const LIMIT_NAMES: [(&str, Option<u32>); 5] = [
    ("DiaCraft1000000000Field", Some(1_000_000_000)),
    ("DiaCraft1000000001Field", None),
    ("DiaCraft4294967296Row", None),
    ("DiaCraft0Coloring", None),
    ("DiaCraft0000000000002Tag", Some(2)),
];

/// Suffixes at the limit of 32 bits, and the number each is.
const LIMIT_SUFFIXES: [(&str, Option<u32>); 5] =
    [("FFFFFFFF", Some(u32::MAX)), ("ffffffff", Some(u32::MAX)), ("100000000", None), ("0000000001", Some(1)), ("+1", None)];

/// A member's name, whose parts are names, dots and digits.
const NAME: &[u8; 6] = b"a.1.2b";

/// A text of the kind `up_to` reads in a `visDGColorItem` text: quotes, commas and the end of a bracketed part, some of them overlapping.
const COLOUR_TEXT: &str = "x','y',u)'z";
/// The bits of the numbers the texts that begin with `1` and with `2` write, for [`literal_by_digit`].
static LITERALS: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];

/// In place of `diacraft_calc::parse_decimal`: any finite number, as `parse_decimal` gives (it gives none for `inf` and `nan`), or none, whatever the text. It keeps
/// what it gave.
fn any_decimal(_text: &str) -> Option<f64> {
    let given: Option<f64> = kani::any();
    if let Some(n) = given {
        kani::assume(n.is_finite());
    }
    let at = CALLS.fetch_add(1, Ordering::Relaxed);
    if let Some(n) = given {
        match at {
            0 | 1 => {
                let at = usize::from(at == 1);
                GIVEN[at].store(true, Ordering::Relaxed);
                BITS[at].store(n.to_bits(), Ordering::Relaxed);
            }
            _ => {}
        }
    }
    given
}

/// The number [`any_decimal`] gave at call `at` (0 or 1), if it gave one.
fn given(at: usize) -> Option<f64> {
    GIVEN[at].load(Ordering::Relaxed).then(|| f64::from_bits(BITS[at].load(Ordering::Relaxed)))
}

#[kani::proof]
#[kani::stub(diacraft_calc::parse_decimal, any_decimal)]
fn an_item_number_is_a_whole_number_from_1_to_the_most() {
    let read = item_number(" 7 ");
    let parsed = given(0);
    if let Some(n) = read {
        assert!((1..=MAX_NUMBER).contains(&n));
        assert_eq!(parsed, Some(f64::from(n)));
    }
    let k: u32 = kani::any();
    if (1..=MAX_NUMBER).contains(&k) && parsed == Some(f64::from(k)) {
        assert_eq!(read, Some(k));
    }
    kani::cover!(read == Some(MAX_NUMBER), "the most");
    kani::cover!(read == Some(1), "the least");
    kani::cover!(parsed.is_some_and(|n| n.fract() == 0.0) & read.is_none(), "a whole number out of range");
    kani::cover!(parsed.is_some_and(|n| (n > 1.0) & (n < 2.0)), "a fraction");
}

#[kani::proof]
#[kani::stub(diacraft_calc::parse_decimal, any_decimal)]
fn a_point_is_two_whole_numbers_from_0_to_6() {
    let read = point("PNT(1,2)");
    let (h, v) = (given(0), given(1));
    if let Some(p) = read {
        assert_eq!(h, Some(f64::from(p.horizontal.value())));
        assert_eq!(v, Some(f64::from(p.vertical.value())));
        assert!(p.horizontal.value() <= 6 && p.vertical.value() <= 6);
    }
    let (a, b): (u8, u8) = (kani::any(), kani::any());
    if a <= 6 && b <= 6 && h == Some(f64::from(a)) && v == Some(f64::from(b)) {
        assert!(read.is_some_and(|p| p.horizontal.value() == a && p.vertical.value() == b));
    }
    kani::cover!(read.is_some_and(|p| (p.horizontal.value() == 6) & (p.vertical.value() == 0)), "far right, below");
    kani::cover!(h.is_some_and(|n| n == -0.0) & read.is_some(), "a negative zero is 0");
    kani::cover!((h == Some(7.0)) & read.is_none(), "past 6");
}

#[kani::proof]
#[kani::unwind(26)]
fn a_colour_row_number_is_at_most_the_most() {
    let at: usize = kani::any();
    kani::assume(at < LIMIT_NAMES.len());
    let (name, number) = LIMIT_NAMES[at];
    assert_eq!(colour_row_parts(name).map(|(n, _)| n), number);
}

#[kani::proof]
#[kani::unwind(12)]
fn a_field_suffix_fits_32_bits() {
    let at: usize = kani::any();
    kani::assume(at < LIMIT_SUFFIXES.len());
    let (suffix, number) = LIMIT_SUFFIXES[at];
    assert_eq!(suffix_number(suffix), number);
}

#[kani::proof]
#[kani::unwind(8)]
fn a_style_is_a_name_less_a_dot_and_digits_at_its_end() {
    let (from, to): (usize, usize) = (kani::any(), kani::any());
    kani::assume(from <= to && to <= NAME.len());
    let Some(name) = NAME.get(from..to).and_then(|b| core::str::from_utf8(b).ok()) else { return };
    let style = style_in(name);
    assert_eq!(style.as_ptr(), name.as_ptr());
    let bytes = name.as_bytes();
    let wanted = match bytes.iter().rposition(|&b| b == b'.') {
        Some(dot) if dot > 0 && dot + 1 < bytes.len() && bytes.iter().skip(dot + 1).all(u8::is_ascii_digit) => dot,
        _ => bytes.len(),
    };
    assert_eq!(style.len(), wanted);
    kani::cover!((from == 2) & (to == 5) & (style.len() == 1), "1 of 1.2");
    kani::cover!((from == 1) & (to == 3) & (style.len() == 2), "a dot at the start is kept");
    kani::cover!((from == 0) & (to == 5) & (style.len() == 3), "a.1 of a.1.2");
    kani::cover!((from == 0) & (to == 6) & (style.len() == 6), "a name ending in a letter");
}

#[kani::proof]
#[kani::unwind(9)]
fn the_middle_place_wins_and_else_the_first_that_fits() {
    let lows: [f64; 7] = kani::any();
    let fits = |v: u8| lows.get(usize::from(v)).is_some_and(|l| (l - 0.0).abs() <= NEAR);
    let found = fitting([0, 1, 2, 3, 4, 5, 6], 3, (0.0, 0.0), |v: u8, _| lows.get(usize::from(v)).copied().unwrap_or(f64::NAN));
    match found {
        Some(v) => {
            assert!(fits(v));
            if v != 3 {
                assert!(!fits(3));
                for u in 0..v {
                    assert!(!fits(u));
                }
            }
        }
        None => {
            for u in 0..7 {
                assert!(!fits(u));
            }
        }
    }
    if fits(3) {
        assert_eq!(found, Some(3));
    }
    kani::cover!(fits(1) & fits(3) & (found == Some(3)), "the middle before an earlier one");
    kani::cover!(fits(4) & fits(5) & (found == Some(4)), "the first of two");
    kani::cover!(lows[0].is_nan() & found.is_none(), "no number fits nothing");
}

/// In place of `icon_rule::literal`: a text that begins with `1` writes the first number of [`LITERALS`], one that begins with `2` the second, and the others none.
/// Any numbers, NaN included: what is proved holds for any `literal` that is a function of the text.
fn literal_by_digit(text: &str) -> Option<f64> {
    match text.as_bytes().first() {
        Some(b'1') => Some(f64::from_bits(LITERALS[0].load(Ordering::Relaxed))),
        Some(b'2') => Some(f64::from_bits(LITERALS[1].load(Ordering::Relaxed))),
        _ => None,
    }
}

/// In place of `str::to_lowercase`, which is the same on texts of ASCII letters, as every text here is.
fn ascii_lowercase(text: &str) -> String {
    text.to_ascii_lowercase()
}

/// No operand, or one of a value or a field: two texts that write numbers and, with `all`, four words (two of which differ only in letter case, and an empty one),
/// else two.
fn any_operand(all: bool) -> Option<Operand> {
    let text = match kani::any::<u8>() {
        0 => return None,
        1 => "1",
        2 => "2",
        3 => "abc",
        4 => "ABC",
        5 if all => "abd",
        6 if all => "",
        _ => return None,
    };
    let kind = if kani::any() { OperandKind::Value } else { OperandKind::Field };
    Some(Operand { kind, text: String::from(text) })
}

fn set_literals() {
    for literal in &LITERALS {
        literal.store(kani::any(), Ordering::Relaxed);
    }
}

fn cmp(x: &Option<Operand>, y: &Option<Operand>) -> std::cmp::Ordering {
    operand_order(x.as_ref(), y.as_ref())
}

fn word(o: &Option<Operand>, w: &str) -> bool {
    o.as_ref().is_some_and(|o| o.text == w)
}

#[kani::proof]
#[kani::stub(crate::draw::data_graphic::icon_rule::literal, literal_by_digit)]
#[kani::stub(str::to_lowercase, ascii_lowercase)]
#[kani::unwind(5)]
fn operands_are_in_a_transitive_order() {
    set_literals();
    let (a, b, c) = (any_operand(false), any_operand(false), any_operand(false));
    let (ab, bc, ac) = (cmp(&a, &b), cmp(&b, &c), cmp(&a, &c));
    if ab.is_le() && bc.is_le() {
        assert!(ac.is_le());
    }
    if (ab.is_lt() && bc.is_le()) || (ab.is_le() && bc.is_lt()) {
        assert!(ac.is_lt());
    }
    if ab.is_eq() && bc.is_eq() {
        assert!(ac.is_eq());
    }
    kani::cover!(word(&a, "2") & word(&b, "1") & ab.is_lt() & bc.is_lt(), "numbers in a row");
    kani::cover!(word(&a, "ABC") & word(&b, "abc") & c.is_none() & ac.is_lt(), "two cases of a word, then none");
}
