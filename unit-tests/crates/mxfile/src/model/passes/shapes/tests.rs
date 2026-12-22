use super::*;

#[test]
fn a_name_a_user_row_keeps_is_cut_and_holds_nothing_xml_cannot() {
    assert_eq!(kept("mxgraph.a\u{1}b\u{FFFE}c"), "mxgraph.abc");
    assert_eq!(kept(&"x".repeat(1_000)).chars().count(), KEPT_NAME_CHARS);
    assert_eq!(kept("caf\u{e9}\t"), "caf\u{e9}\t");
}
