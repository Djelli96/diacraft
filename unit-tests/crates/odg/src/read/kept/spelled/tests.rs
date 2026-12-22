use super::*;

#[test]
fn a_size_is_held_only_when_it_is_above_zero() {
    for text in ["18pt", "0.25in", "150%", "0.5cm"] {
        assert!(size_is_positive(text), "{text}");
    }
    for text in ["0pt", "0in", "0%", "-1pt", "big", "", "pt", "%"] {
        assert!(!size_is_positive(text), "{text}");
    }
}

#[test]
fn every_mapped_text_property_feeds_a_group_of_the_style_it_is_in() {
    for p in [P::FontSize, P::FontWeight, P::FontStyle, P::FontVariant, P::FontWeightComplex, P::FontStyleComplex, P::Color, P::TextTransform] {
        assert!(group_of(p).is_some() && text_attribute(p).is_some(), "{p:?}");
    }
    assert_eq!(group_of(P::FontWeight), Some(TextGroup::Style));
    assert_eq!(group_of(P::FontName), Some(TextGroup::Font));
    assert_eq!(group_of(P::Fill), None, "a graphic property feeds no group of the text");
}
