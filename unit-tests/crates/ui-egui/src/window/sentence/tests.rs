use super::*;

/// The first letter goes up and the rest stays as it is, whatever alphabet it is in; nothing is made of nothing.
#[test]
fn the_first_letter_goes_up_and_no_full_stop_is_added() {
    assert_eq!(capitalised("nothing is selected"), "Nothing is selected");
    assert_eq!(capitalised("éclair AbC"), "Éclair AbC");
    assert_eq!(capitalised("ß"), "SS");
    assert_eq!(capitalised("  blanks"), "  blanks");
    assert_eq!(capitalised(""), "");
}

/// A sentence has its blanks taken off, its first letter up and one full stop, which is not added to words that end with one.
#[test]
fn a_sentence_is_trimmed_capitalised_and_ends_with_one_full_stop() {
    assert_eq!(sentence("the margins leave no room"), "The margins leave no room.");
    assert_eq!(sentence("  already said.  "), "Already said.");
    assert_eq!(sentence("Done."), "Done.");
    assert_eq!(sentence(""), ".");
}
