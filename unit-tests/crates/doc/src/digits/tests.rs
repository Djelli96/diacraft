use super::{digits, flag};

#[test]
fn a_text_of_digits_is_its_number() {
    assert_eq!(digits::<u32>("0"), Some(0));
    assert_eq!(digits::<u32>("42"), Some(42));
    assert_eq!(digits::<u32>("4294967295"), Some(u32::MAX));
    assert_eq!(digits::<u64>("18446744073709551615"), Some(u64::MAX));
    assert_eq!(digits::<i64>("9223372036854775807"), Some(i64::MAX));
}

#[test]
fn leading_zeros_are_digits_whatever_their_number() {
    assert_eq!(digits::<u32>("007"), Some(7));
    assert_eq!(digits::<u32>("00000000001"), Some(1));
    assert_eq!(digits::<u32>(&"0".repeat(500)), Some(0));
}

#[test]
fn a_number_past_the_type_is_none() {
    assert_eq!(digits::<u32>("4294967296"), None);
    assert_eq!(digits::<u64>("18446744073709551616"), None);
    assert_eq!(digits::<i64>("9223372036854775808"), None);
    assert_eq!(digits::<u8>("256"), None);
}

#[test]
fn an_empty_text_a_sign_a_blank_and_a_separator_are_none() {
    for text in ["", "+1", "-1", "-0", " 1", "1 ", "1 2", "\t1", "1\n", "1_0", "1,0", "1.0", "1e3", "0x10", "٣", "１２"] {
        assert_eq!(digits::<u32>(text), None, "{text:?}");
        assert_eq!(digits::<i64>(text), None, "{text:?}");
    }
}

#[test]
fn a_flag_is_one_zero_true_or_false() {
    assert_eq!(flag("1"), Some(true));
    assert_eq!(flag("true"), Some(true));
    assert_eq!(flag("0"), Some(false));
    assert_eq!(flag("false"), Some(false));
}

#[test]
fn a_blank_another_case_and_any_other_word_are_no_flag() {
    for text in ["", " 1", "1 ", "0\n", "True", "FALSE", "yes", "no", "on", "off", "2", "01", "-0"] {
        assert_eq!(flag(text), None, "{text:?}");
    }
}
