use diacraft_engine::doc::{RawAttrs, RawNode, VsdxHeld};

use super::*;

fn part() -> Arc<RawElement> {
    Arc::new(RawElement { name: Arc::from("Windows"), attrs: RawAttrs::new(), children: Vec::new() })
}

#[test]
fn parts_are_the_same_by_pointer() {
    let (a, b) = (part(), part());
    assert!(same_part(Some(&a), Some(&Arc::clone(&a))));
    assert!(!same_part(Some(&a), Some(&b)), "equal parts that are two allocations are two parts");
    assert!(same_part(None, None));
    assert!(!same_part(Some(&a), None) && !same_part(None, Some(&a)));
}

#[test]
fn a_drawing_with_no_part_shows_a_new_drawings_settings() {
    assert_eq!(window_settings_of(&Document::new_blank()), NEW_DRAWING);
    assert_eq!(windows_part(Some(&Document::new_blank())), None);
    let mut doc = Document::new_blank();
    let p = part();
    doc.vsdx = Some(Arc::new(VsdxHeld { windows: Some(Arc::clone(&p)), ..VsdxHeld::default() }));
    assert!(same_part(windows_part(Some(&doc)).as_ref(), Some(&p)));
    assert_eq!(window_settings_of(&doc), NEW_DRAWING, "a part with no drawing window holds no settings");
    let window =
        RawElement { name: Arc::from("Window"), attrs: RawAttrs::from_pairs([("ID", "0"), ("WindowType", "Drawing")]), children: Vec::new() };
    let p = Arc::new(RawElement { children: vec![RawNode::Element(window)], ..RawElement::clone(&p) });
    doc.vsdx = Some(Arc::new(VsdxHeld { windows: Some(p), ..VsdxHeld::default() }));
    assert_eq!(window_settings_of(&doc), diacraft_engine::view::NO_VALUE, "a drawing window that holds no value");
}
