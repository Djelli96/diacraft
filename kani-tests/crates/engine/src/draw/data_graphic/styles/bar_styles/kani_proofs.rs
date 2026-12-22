use crate::draw::data_graphic::definition::{ColoringMethod, Item, ItemType, Position};

/// Sizes of a drawing at the edges of `f64`: none, a negative zero, the least, a small one, sizes a style gives, the most and a negative. Not NaN: a length
/// divided by NaN is NaN, which Kani's check of NaN on division reports, though `stretch` then gives 1 and 1, as NaN is not finite. Not an infinity: Kani 0.68
/// reports NaN on division for a finite number divided by an infinity, though it proves the quotient 0 in the same run (a fault of Kani's; `stretch` gives 1
/// and 1 for it, as 0 is not above 0).
const SIZES: [f64; 10] = [0.0, -0.0, 5e-324, 1e-300, 1.0, 13.3, 60.0, 1e300, f64::MAX, -1.0];

#[kani::proof]
#[kani::unwind(10)]
fn a_field_row_is_field_2_to_field_5_in_any_letter_case() {
    let bytes: [u8; 8] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= 8);
    for byte in bytes {
        kani::assume(byte.is_ascii());
    }
    let read = core::str::from_utf8(&bytes[..len]);
    assert!(read.is_ok());
    let Ok(name) = read else { return };
    let lower = |at: usize| bytes[at].to_ascii_lowercase();
    let field = (len == 7)
        & (lower(0) == b'f')
        & (lower(1) == b'i')
        & (lower(2) == b'e')
        & (lower(3) == b'l')
        & (lower(4) == b'd')
        & (bytes[5] == b' ')
        & (b'2'..=b'5').contains(&bytes[6]);
    let got = field_number(name);
    assert_eq!(got, field.then(|| usize::from(bytes[6] - b'0')));
    if let Some(n) = got {
        assert!((2..=5).contains(&n));
    }
    kani::cover!((got == Some(5)) & (bytes[0] == b'F') & (bytes[1] == b'I'), "FIeld 5");
    kani::cover!((len == 7) & (got.is_none()) & (lower(0) == b'f') & (bytes[6] == b'1'), "Field 1");
}

/// In place of `settings::inches`: any number from the least to the most asked, whatever the item says.
fn any_inches(_item: &Item, _name: &str, _otherwise: f64, (least, most): (f64, f64)) -> f64 {
    let n: f64 = kani::any();
    kani::assume((n >= least) & (n <= most));
    n
}

/// The one smaller retry of the first form, which ran past 600 s with both sizes any `f64`: each size of [`SIZES`] in turn, as a constant, both ways.
/// The unwind covers the compare of a name with `Callout Height`, fourteen bytes.
#[kani::proof]
#[kani::unwind(16)]
#[kani::stub(crate::draw::data_graphic::settings::inches, any_inches)]
fn an_item_stands_a_finite_positive_number_of_times_its_size() {
    let item = Item {
        kind: ItemType::DataBar,
        field: String::new(),
        style: String::new(),
        details: Vec::new(),
        rules: Vec::new(),
        coloring: ColoringMethod::Unique,
        assignments: Vec::new(),
        other_assignments: Vec::new(),
        use_default_position: true,
        position: Position::default(),
        tag: String::new(),
        number: 0,
    };
    let name = if kani::any() { HEIGHT } else { WIDTH };
    let pick: u8 = kani::any();
    kani::assume(pick < 3);
    let grows = [Grows::Wide, Grows::Tall, Grows::Both][usize::from(pick)];
    let mut at = 0;
    while at < SIZES.len() {
        let size = (SIZES[at], SIZES[SIZES.len() - 1 - at]);
        let (across, up) = stretch(&item, name, size, grows);
        assert!(across.is_finite() & (across > 0.0) & up.is_finite() & (up > 0.0));
        kani::cover!((across > 1.0) & (grows == Grows::Wide) & (at == 6), "wider");
        kani::cover!((up < 1.0) & (grows == Grows::Tall), "lower");
        at += 1;
    }
    std::mem::forget(item);
}
