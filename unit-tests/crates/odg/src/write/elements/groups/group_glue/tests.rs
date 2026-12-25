use super::*;

/// The entry of a group with the attributes `attrs`.
fn entry(attrs: &[(&str, &str)]) -> El {
    let said: String = attrs.iter().map(|(name, value)| format!(" {name}=\"{value}\"")).collect();
    diacraft_container::xml::parse(format!("<group{said}/>").as_bytes()).expect("an element")
}

#[test]
fn what_an_entry_is_given_is_what_it_says() {
    for glue in [GroupGlue::Own, GroupGlue::Sides([3, 1, 2, 0])] {
        let (name, value) = glue.attr();
        assert_eq!(GroupGlue::of_entry(&entry(&[(&name, &value)])), Some(glue), "{name}={value}");
    }
}

#[test]
fn a_value_that_is_none_says_nothing() {
    for (name, value) in [
        ("glue", "theirs"),
        ("glue", ""),
        ("sides", "0 1 2"),
        ("sides", "0 1 2 2"),
        ("sides", "0 1 2 4"),
        ("sides", "0 1 2 3 0"),
        ("sides", "a b c d"),
    ] {
        assert_eq!(GroupGlue::of_entry(&entry(&[(name, value)])), None, "{name}={value}");
    }
    assert_eq!(GroupGlue::of_entry(&entry(&[])), None);
}

#[test]
fn a_row_has_the_id_of_its_side_or_the_id_of_its_own_element() {
    let sides = GroupGlue::Sides([3, 1, 2, 0]);
    assert_eq!([0, 1, 2, 3, 4].map(|row| sides.id(row)), [Some(3), Some(1), Some(2), Some(0), None]);
    assert_eq!([0, 3, 4, u32::MAX].map(|row| GroupGlue::Own.id(row)), [Some(4), Some(7), Some(8), None]);
}
