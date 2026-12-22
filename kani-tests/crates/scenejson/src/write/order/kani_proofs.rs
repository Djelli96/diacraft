//! The order keys of a scene's elements.
use super::*;

/// The letters as one number, in the order that a plain comparison of the keys puts them: the first letter counts most, and a key that ends is before one that goes on.
fn rank(letters: [u8; 4]) -> u32 {
    u32::from_be_bytes(letters)
}

/// For **every** two elements of a scene, one before the other, up to the last that has a key of three digits: both have a key, of letters and digits alone, and the first key is the lesser.
#[kani::proof]
fn the_keys_rise_with_the_elements() {
    let (first, second): (u32, u32) = (kani::any(), kani::any());
    kani::assume(first < second && second < THREE as u32);
    match (letters(first as usize), letters(second as usize)) {
        (Some(a), Some(b)) => {
            assert!(rank(a) < rank(b));
            // `a`, `b` and `c` say how many digits follow, so no key is the start of another.
            let digits = a.iter().filter(|letter| **letter != 0).count() - 1;
            assert!(a[0] == b'a' + (digits as u8 - 1));
            assert!(a.iter().take(digits + 1).all(u8::is_ascii_alphanumeric));
        }
        _ => {
            assert!(false, "an element of a scene has a key");
        }
    }
    kani::cover!((first == 61) & (second == 62), "from one digit to two");
    kani::cover!((first == 3_905) & (second == 3_906), "from two digits to three");
    kani::cover!(second == 99_999, "the last element of the largest scene");
}

/// Past the keys of three digits there is none.
#[kani::proof]
fn there_is_no_key_past_the_last() {
    let n: usize = kani::any();
    assert!(letters(n).is_none() == (n >= THREE));
    assert!(THREE > 100_000, "more than the elements of any scene");
    kani::cover!(n == THREE, "the first with none");
}
