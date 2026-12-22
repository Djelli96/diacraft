use diacraft_doc::SECTION_NAMES;

use super::*;

/// Each name is one the model lists, and the words a formula uses for two of them are not: a reader that built a section by such a word would build one no
/// other part of the model knows.
#[test]
fn each_name_is_a_name_of_the_models_list_and_the_formulas_spellings_are_not() {
    for name in [PROPERTY, CONTROL, USER] {
        assert!(SECTION_NAMES.contains(&name), "{name}");
    }
    for spelled in ["Prop", "Controls"] {
        assert!(!SECTION_NAMES.contains(&spelled), "{spelled} is how a formula writes a section, not the section's name");
    }
}
