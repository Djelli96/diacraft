use super::*;

fn given(text: &str) -> Vec<f64> {
    Angles::parse(text).unwrap().degrees().collect()
}

#[test]
fn a_box_lists_up_to_ten_numbers_apart_by_commas() {
    assert_eq!(given("30, 90"), [30.0, 90.0]);
    assert_eq!(given(" 30,60 ,  90 "), [30.0, 60.0, 90.0]);
    assert_eq!(given("35.264, -30, 360, -360, 0"), [35.264, -30.0, 360.0, -360.0, 0.0]);
    assert_eq!(given("1,2,3,4,5,6,7,8,9,10").len(), MAX_ANGLES);
    for none in ["", "   ", "\t"] {
        assert!(Angles::parse(none).unwrap().is_empty(), "{none:?}");
    }
}

#[test]
fn an_entry_that_is_no_angle_is_refused_by_its_place_and_an_eleventh_by_the_count() {
    let refused = |text: &str| Angles::parse(text).unwrap_err().to_string();
    assert_eq!(refused("30, x"), "isometric angle 2 is `x`, not a number of degrees from -360 to 360");
    assert_eq!(refused("30,, 60"), "isometric angle 2 is empty: give numbers of degrees from -360 to 360, separated by commas");
    assert_eq!(refused("30,"), "isometric angle 2 is empty: give numbers of degrees from -360 to 360, separated by commas");
    for far in ["361", "-360.5", "NaN", "inf", "1e400", "30 60", "30°"] {
        assert!(refused(far).starts_with("isometric angle 1 is `"), "{far}");
    }
    assert_eq!(refused("1,2,3,4,5,6,7,8,9,10,11"), "11 isometric angles are given and at most 10 are taken");
    assert_eq!(Angles::new(&[0.0; 11]), Err(NotAngles::TooMany(11)));
    assert!(Angles::new(&[30.0, f64::NAN]).is_err() && Angles::new(&[f64::INFINITY]).is_err());
}

#[test]
fn the_text_and_the_words_of_a_list_give_the_list_back() {
    for text in ["", "30", "30, 60, 90", "35.264389, -0.5, 0.000001"] {
        let angles = Angles::parse(text).unwrap();
        assert_eq!(angles.text(), text);
        assert_eq!(Angles::parse(&angles.text()), Ok(angles));
        assert_eq!(Angles::of_words(&angles.words()), angles);
    }
    let finer = Angles::parse("30.00000049").unwrap();
    assert_eq!(finer.text(), "30", "a millionth of a degree is the least told apart");
}

#[test]
fn a_files_list_is_read_as_far_as_it_holds_angles() {
    let words = |list: &[&str]| -> Vec<Arc<str>> { list.iter().map(|w| Arc::from(*w)).collect() };
    let read = |list: &[&str]| Angles::of_words(&words(list)).degrees().collect::<Vec<_>>();
    assert_eq!(read(&["30", "ninety", "", "1e9", " 90 "]), [30.0, 90.0]);
    let many: Vec<String> = (0..40).map(|n| n.to_string()).collect();
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    assert_eq!(read(&many).len(), MAX_ANGLES);
}
