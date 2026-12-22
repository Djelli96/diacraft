use super::*;
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};

#[test]
fn a_tie_matches_only_the_whole_id() {
    let doc = DocBuilder::new()
        .page(
            1,
            PageBuilder::new()
                .shape(ShapeBuilder::new(5).row_cell("User", None, RowKey::name("Timeline"), "Value", "42.25"))
                .shape(ShapeBuilder::new(6).row_cell("User", None, RowKey::name("Timeline"), "Value", "42")),
        )
        .build();
    assert_eq!(tied(&doc, 1, "Timeline", 42), vec![6], "42.25 is not 42");
    assert!(tied(&doc, 1, "Timeline", 43).is_empty());
}

#[test]
fn master_stand_ins_with_no_ids_left_are_refused_and_change_nothing() {
    let mut doc = DocBuilder::new()
        .master(7, MasterBuilder::new().shape(ShapeBuilder::new(50).child(ShapeBuilder::new(51)).child(ShapeBuilder::new(52))))
        .page(
            1,
            PageBuilder::new()
                .shape(ShapeBuilder::new(1).group().master(7).child(ShapeBuilder::new(60).master_shape(51)))
                .shape(ShapeBuilder::new(u32::MAX).cell("PinX", "1").cell("PinY", "1").cell("Width", "1").cell("Height", "1")),
        )
        .build();
    let before = doc.clone();
    // The member 52 has no stand-in, and there is no id left for one.
    let got = replace_members(&mut doc, 1, 1, vec![Arc::new(Shape::new(2))]);
    assert!(matches!(&got, Err(problem) if problem.message.contains("no shape ids are left")), "{got:?}");
    assert_eq!(doc, before, "a refusal changes nothing");
}
