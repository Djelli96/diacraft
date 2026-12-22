use super::*;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

#[test]
fn a_calendar_with_no_ids_left_is_refused_and_changes_nothing() {
    let mut doc = DocBuilder::new()
        .page(
            1,
            PageBuilder::new()
                .shape(ShapeBuilder::new(1).group().cell("Width", "2").cell("Height", "2"))
                .shape(ShapeBuilder::new(u32::MAX).cell("PinX", "1").cell("PinY", "1").cell("Width", "1").cell("Height", "1")),
        )
        .build();
    let before = doc.clone();
    let today = jiff::civil::date(2026, 11, 15);
    let ask = Request { month: Some(2), year: Some(2026), ..Request::default() };
    let got = calendar(&mut doc, 1, 1, Kind::Month, &ask, today);
    assert!(matches!(&got, Err(problem) if problem.message.contains("no shape ids are left")), "{got:?}");
    assert_eq!(doc, before, "a refusal changes nothing");
}
