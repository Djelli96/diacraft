use super::*;
use diacraft_doc::{Owner, ShapeRef};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

#[test]
fn a_name_is_read_bare_when_the_parser_reads_it_back_as_that_one_name() {
    let read = |name: &str| bare_segments(name).map(|s| s.iter().map(|s| s.name.to_string()).collect::<Vec<_>>());
    assert_eq!(read("Door"), Some(vec!["Door".to_owned()]));
    assert_eq!(read("Step.3"), Some(vec!["Step".to_owned(), "3".to_owned()]));
    assert_eq!(read("Tür_2.07"), Some(vec!["Tür_2".to_owned(), "07".to_owned()]));
    // A name with spaces and points is one name before a `!`.
    assert_eq!(read("Left Door"), Some(vec!["Left Door".to_owned()]));
    assert_eq!(read("Big disc.8"), Some(vec!["Big disc".to_owned(), "8".to_owned()]));
    assert_eq!(read("A.B"), Some(vec!["A".to_owned(), "B".to_owned()]));
    assert_eq!(read("Step.3.4").map(|parts| parts.join(".")), Some("Step.3.4".to_owned()));
    assert_eq!(read("a@b"), Some(vec!["a@b".to_owned()]));
    for needs_quotes in ["Left-Door", "Door ", " Door", "3D", "a!b", "x[1]", "it's", "F(1)", "1+2", "On/Off", "a GT b", ""] {
        assert_eq!(read(needs_quotes), None, "{needs_quotes}");
    }
}

#[test]
fn the_references_of_a_formula_are_the_same_where_only_quotes_were_dropped() {
    assert!(same_references("'Big disc'!Width+1", "Big disc!Width+1"));
    assert!(same_references("Width + 'Step.3'!Width", "Width + Step.3!Width"));
    // The name takes in the word before it, and the formula has one reference where it had two.
    assert!(!same_references("Width GT 'Big disc'!Width", "Width GT Big disc!Width"));
    // A text that does not parse has no references to compare.
    assert!(!same_references("'Big disc'!Width", "Big disc!"));
}

#[test]
fn words_of_their_own_functions_and_sections_keep_their_quotes() {
    for word in [
        "Sheet",
        "thepage",
        "TheDoc",
        "STYLES",
        "Pages",
        "Masters",
        "true",
        "False",
        "Sum",
        "GUARD",
        "User",
        "prop",
        "Char",
        "Character",
        "Geometry",
        "geometry12",
    ] {
        assert!(reserved(word), "{word}");
    }
    for word in ["Door", "Step", "Rectangle", "Geometrya", "Geo", "Sheets", "Left_Door"] {
        assert!(!reserved(word), "{word}");
    }
}

#[test]
fn the_quotes_stay_where_the_bare_name_no_longer_fits_the_parts_the_call_has_left() {
    let page = PageBuilder::new().shape(ShapeBuilder::new(1).named("Step.3", "Step.3")).shape(ShapeBuilder::new(2).named("Probe", "Probe"));
    let doc = DocBuilder::new().page(1, page).build();
    let sheet = SheetRef::Shape(ShapeRef::top(Owner::Page(1), 1));
    let mut ctx = context();
    let mut entered = Entered::new(&doc, &mut ctx);
    let typed = Arc::new(parse("'Step.3'!Width"));
    // A name without its quotes is one part more: with none left to give, the formula is kept as typed.
    let mut left = 0;
    assert_eq!(&*entered.formula(&sheet, Arc::clone(&typed), &mut left).source, "'Step.3'!Width");
    assert_eq!(left, 0);
    let mut left = 1;
    assert_eq!(&*entered.formula(&sheet, typed, &mut left).source, "Step.3!Width");
    assert_eq!(left, 0, "the part it took");
}
