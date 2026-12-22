use super::Names;

fn given(labels: &[&str]) -> Vec<String> {
    let mut names = Names::default();
    labels.iter().map(|label| names.give(label)).collect()
}

#[test]
fn a_name_is_made_of_its_label_and_is_given_once() {
    assert_eq!(given(&["weight", "weight", "Weight", "node weight", "1st"]), ["weight", "weight_2", "Weight_3", "node_weight", "_1st"]);
    assert_eq!(given(&["a", "a_2", "a", "a"]), ["a", "a_2", "a_3", "a_4"], "a name that is there already is passed over");
    assert_eq!(given(&["", "?!", "Property1"]), ["Property1", "Property2", "Property1_2"]);
}

#[test]
fn a_long_label_leaves_room_for_the_number() {
    let long = "x".repeat(500);
    let names = given(&[&long, &long]);
    assert!(names.iter().all(|name| name.chars().count() <= 128), "{names:?}");
    assert_ne!(names[0], names[1]);
}
