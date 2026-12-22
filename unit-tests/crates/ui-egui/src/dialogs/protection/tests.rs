use super::*;

fn shape(on: &[&str]) -> Value {
    let locks = json_object(Lock::ALL.iter().map(|l| (l.word().to_owned(), json!(on.contains(&l.word())))));
    json!({"id": 1, "locks": locks})
}

#[test]
fn a_box_is_ticked_when_every_shape_has_the_lock_clear_when_none_and_mixed_when_they_differ() {
    let folded = fold(&[shape(&["width", "height"]), shape(&["width"])]);
    assert_eq!(folded[0], Pressed::On, "width");
    assert_eq!(folded[1], Pressed::Part, "height");
    assert_eq!(folded[2], Pressed::Off, "aspect");
}

#[test]
fn ok_sends_only_the_boxes_that_changed() {
    let mut d = ProtectionDialog { ids: vec![1], page: 1, start: [Pressed::Off; BOXES], draft: [None; BOXES], error: None };
    d.start[0] = Pressed::On;
    d.start[1] = Pressed::Part;
    d.draft[0] = Some(true);
    d.draft[1] = Some(true);
    d.draft[3] = Some(true);
    d.draft[4] = Some(false);
    assert_eq!(Value::Object(d.changed()), json!({"height": true, "move_x": true}));
}
