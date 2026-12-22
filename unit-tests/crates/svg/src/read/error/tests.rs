use super::*;

#[test]
fn a_refusal_lists_what_it_found_in_words() {
    let e = ReadError::Unsupported { features: vec![Feature::Image, Feature::Mask, Feature::Filter] };
    assert_eq!(e.to_string(), "The SVG drawing cannot be turned into shapes. It uses pictures, masks and filter effects.");
    assert_eq!(e.class(), "svg_unsupported");
    assert_eq!(ReadError::TooLarge { what: "shapes", limit: 3 }.to_string(), "The SVG drawing is too large: it holds more than 3 shapes.");
}
