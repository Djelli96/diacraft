use diacraft_testkit::fixtures::blank_document;

use super::*;

/// The preview keeps what the new shape names, and its size and places are as they were before the words were kept.
#[test]
fn a_preview_keeps_the_categories_the_dropped_shape_names_and_its_size_and_places() {
    let doc = blank_document();
    let preview = |id: &str| drop_preview(&doc, 1, DropMaster::Stock(stencil::find_master(id).unwrap()), (4.0, 5.0)).unwrap();
    const MM: f64 = 1.0 / 25.4;
    let near = |a: f64, b: f64| (a - b).abs() < 1.0e-6;
    let (member, separator, class) = (preview("uml-class.member"), preview("uml-class.separator"), preview("uml-class.class"));
    assert_eq!(member.categories(), ["Member"]);
    assert_eq!(separator.categories(), ["Separator"]);
    assert!(class.categories().is_empty(), "{:?}", class.categories());
    assert!(preview("rectangle").categories().is_empty());
    assert!(near(member.width(), 48.0 * MM) && near(member.height(), 6.35 * MM), "{} {}", member.width(), member.height());
    assert!(member.points_at((4.0, 5.0)).is_empty());
    // The fixture page is a US one, so the Class is the US variant, in inches.
    assert!(near(class.width(), 2.5) && near(class.height(), 1.03125), "{} {}", class.width(), class.height());
    assert_eq!(class.points_at((4.0, 5.0)).len(), 4);
}
