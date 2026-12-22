    let doc = DocBuilder::new()
        .page(
            1,
            PageBuilder::new().shape(
                ShapeBuilder::new(1)
/// The words name the shape and why; several are named five at most and the rest counted.
#[test]
fn the_words_name_each_shape_and_why_it_was_passed_over() {
    let one = Passed { id: 4, name: "Sheet.4".to_owned(), why: Why::Own(Lock::Delete) };
    assert_eq!(passed_words(std::slice::from_ref(&one), "deleted").unwrap(), "Sheet.4 is locked against deletion, so it was not deleted");
    let held = Passed { id: 2, name: "Group.2".to_owned(), why: Why::Holds { member: "Sheet.3".to_owned(), lock: Lock::Delete } };
    assert_eq!(passed_words(&[held], "deleted").unwrap(), "Group.2 holds Sheet.3, which is locked against deletion, so it was not deleted");
    let member = Passed { id: 3, name: "Sheet.3".to_owned(), why: Why::InGroup { group: "Group.2".to_owned() } };
    assert_eq!(
        passed_words(&[member], "deleted").unwrap(),
        "Sheet.3 is in Group.2, which is locked against changes to its members, so it was not deleted"
    );
    assert_eq!(passed_words(&[], "deleted"), None);
    let many: Vec<Passed> = (1..=7).map(|id| Passed { id, name: format!("Sheet.{id}"), why: Why::Own(Lock::Format) }).collect();
    let words = passed_words(&many, "formatted").unwrap();
    assert!(words.starts_with("7 shapes were not formatted, as their locks say: Sheet.1 (is locked against formatting)"), "{words}");
    assert!(words.ends_with("Sheet.5 (is locked against formatting), and 2 more"), "{words}");
}
