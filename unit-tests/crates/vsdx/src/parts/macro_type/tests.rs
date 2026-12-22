use super::{VBA_CONTENT_TYPE, is_macro_type};

#[test]
fn a_macro_type_is_compared_without_regard_to_ascii_case() {
    assert!(is_macro_type(VBA_CONTENT_TYPE));
    assert!(is_macro_type("application/vnd.ms-office.VBAProject"));
    assert!(is_macro_type("APPLICATION/VND.MS-OFFICE.VBAPROJECT"));
}

#[test]
fn a_longer_type_that_starts_with_the_macro_type_is_one() {
    assert!(is_macro_type("application/vnd.ms-office.vbaProjectSignature"));
    assert!(is_macro_type("application/vnd.ms-office.VBAProjectSignatureAgile"));
}

#[test]
fn a_shorter_type_or_one_with_no_ascii_at_the_cut_is_not_one() {
    assert!(!is_macro_type(""));
    assert!(!is_macro_type("application/vnd.ms-office.vba"));
    assert!(!is_macro_type("application/vnd.ms-office.vbaProjecé"));
    assert!(!is_macro_type("applicátion/vnd.ms-office.vbaProject"));
}
