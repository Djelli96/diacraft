use super::*;

/// The name a master's instances go by.
#[test]
fn a_masters_base_name_is_clean_cut_and_never_empty() {
    assert_eq!(base_name("Rectangle"), "Rectangle");
    assert_eq!(base_name(""), "Shape");
    assert_eq!(base_name("   "), "Shape");
    assert_eq!(base_name("\u{7}\n"), "Shape");
    assert_eq!(base_name("a\u{0}b"), "ab");
    assert_eq!(base_name(&"x".repeat(500)).chars().count(), 200);
    assert_eq!(base_name(&"é".repeat(500)).chars().count(), 200);
}

/// On a drawing built by hand: the page's names, at any depth, as written, the shape asked about apart.
#[test]
fn a_name_is_held_by_any_shape_of_the_page_but_the_one_excepted() {
    let mut doc = Document::new_blank();
    let page = doc.pages.get(0).map(|p| p.id).unwrap_or_default();
    let mut group = Shape::new(1);
    let mut member = Shape::new(2);
    set_name(&mut member, Arc::from("Member"));
    group.children.push(Arc::new(member));
    set_name(&mut group, Arc::from("Group"));
    crate::draw::page_mut(&mut doc, page).into_iter().for_each(|p| p.push_shape(Arc::new(group.clone())));
    assert_eq!(&*instance_name(&doc, page, "Member", 9, None), "Member.9", "a member holds it");
    assert_eq!(&*instance_name(&doc, page, "member", 9, None), "member", "letter case counts");
    assert_eq!(&*instance_name(&doc, page, "Group", 9, Some(1)), "Group", "the shape itself does not");
    assert_eq!(&*instance_name(&doc, page, "Member", 9, Some(1)), "Member", "nor what is in it");
    assert_eq!(&*instance_name(&doc, page, "Member", 9, Some(2)), "Member", "the member excepted");
    assert_eq!(&*instance_name(&doc, 77, "Group", 9, None), "Group", "a page that is not there holds nothing");
}

/// A member a drawing marks deleted (`Del`) is no shape of the page: it holds no name.
#[test]
fn a_deleted_member_holds_nothing() {
    let mut doc = Document::new_blank();
    let page = doc.pages.get(0).map(|p| p.id).unwrap_or_default();
    let mut group = Shape::new(1);
    let mut gone = Shape::new(2);
    set_name(&mut gone, Arc::from("Member"));
    gone.del = true;
    let mut inner = Shape::new(3);
    set_name(&mut inner, Arc::from("Separator"));
    gone.children.push(Arc::new(inner));
    group.children.push(Arc::new(gone));
    crate::draw::page_mut(&mut doc, page).into_iter().for_each(|p| p.push_shape(Arc::new(group.clone())));
    assert_eq!(&*instance_name(&doc, page, "Member", 9, None), "Member");
    assert_eq!(&*instance_name(&doc, page, "Separator", 9, None), "Separator", "nor what is in it");
}

/// By the same rule: a cut name and "Shape" are compared as they are written.
#[test]
fn the_cut_name_is_the_one_compared() {
    let mut doc = Document::new_blank();
    let page = doc.pages.get(0).map(|p| p.id).unwrap_or_default();
    let long = "y".repeat(300);
    let first = instance_name(&doc, page, &long, 1, None);
    assert_eq!(first.chars().count(), 200);
    let mut shape = Shape::new(1);
    set_name(&mut shape, first);
    let mut empty = Shape::new(2);
    set_name(&mut empty, instance_name(&doc, page, " ", 2, None));
    assert_eq!(empty.name.as_deref(), Some("Shape"));
    for one in [shape, empty] {
        crate::draw::page_mut(&mut doc, page).into_iter().for_each(|p| p.push_shape(Arc::new(one.clone())));
    }
    assert_eq!(instance_name(&doc, page, &long, 3, None).chars().count(), 202);
    assert_eq!(&*instance_name(&doc, page, "", 3, None), "Shape.3");
}
