use super::*;

#[test]
fn an_org_chart_compare_type_says_the_same_words_as_another_drawing() {
    for newer in [true, false] {
        let org = compare_type_words(newer);
        let other = compare_type_words(newer);
        assert_eq!(org, other);
        let expected = if newer {
            "This drawing is newer: show the changes made to it"
        } else {
            "This drawing is older: show the changes made to the other drawing"
        };
        assert_eq!(org, expected);
    }
}
