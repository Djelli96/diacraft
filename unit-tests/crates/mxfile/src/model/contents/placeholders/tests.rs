use super::*;

#[test]
fn a_kind_is_one_of_five_and_a_piece_compares_by_what_it_holds() {
    assert_eq!(Piece::Field(Kind::PageName, "P".into()), Piece::Field(Kind::PageName, "P".into()));
    assert_ne!(Piece::Text("a".into()), Piece::Field(Kind::FileName, "a".into()));
}
