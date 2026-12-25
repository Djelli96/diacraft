use super::*;

/// Each attribute that is said for another script type finds the one it stands beside, and a writer of one writes both.
#[test]
fn an_attribute_is_said_with_the_ones_of_the_other_scripts() {
    let said = |local| each(local).collect::<Vec<_>>();
    assert_eq!(said("font-size"), [(Ns::Fo, "font-size"), (Ns::Style, "font-size-asian"), (Ns::Style, "font-size-complex")]);
    assert_eq!(said("font-weight"), [(Ns::Fo, "font-weight"), (Ns::Style, "font-weight-asian")]);
    assert_eq!(said("font-variant"), [(Ns::Fo, "font-variant")]);
    for first in ["font-size", "font-weight", "font-style"] {
        assert_eq!(first_of(Ns::Fo, first), None);
        assert!(each(first).skip(1).all(|(ns, local)| first_of(ns, local) == Some(first)));
    }
    // The bits of right-to-left words are cells of their own, and a name of another namespace is another attribute.
    assert_eq!((first_of(Ns::Style, "font-weight-complex"), first_of(Ns::Fo, "font-size-asian")), (None, None));
}
