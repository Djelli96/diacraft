use super::*;

/// The `Style` cell of the `Character` row `char_row` writes for a label whose format has `bits`.
fn style_of(bits: u8) -> f64 {
    let key = CharKey { font: Arc::from("Arial"), size: 1.0_f64.to_bits(), bits, strike: false, pos: 0, rgb: [0, 0, 0], trans: 0_f64.to_bits() };
    let row = char_row(0, &key);
    row.cells.get("Style").and_then(|cell| cell.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap()
}

#[test]
fn a_bold_label_has_both_bold_bits_in_its_style_cell() {
    assert_eq!(style_of(1), 17.0, "bold sets bit 1 and the complex script bold bit 16");
}

#[test]
fn a_bold_and_italic_label_has_both_bits_of_each_in_its_style_cell() {
    assert_eq!(style_of(1 | 2), 51.0, "bold and italic set bits 1, 16, 2 and 32");
}
