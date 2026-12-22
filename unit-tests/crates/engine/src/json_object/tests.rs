use serde_json::{Map, Value, json};

use super::json_object;

#[test]
fn json_object_makes_the_object_that_collect_makes() {
    // Keys that repeat and that differ only by case, in no order: the last of two equal keys wins.
    let pairs = || [("b", 1), ("a", 2), ("B", 3), ("a", 4), ("b", 5)].into_iter().map(|(k, v)| (k.to_owned(), json!(v)));
    let ours = json_object(pairs());
    assert_eq!(ours, pairs().collect::<Map<String, Value>>());
    assert_eq!(ours.len(), 3);
    assert_eq!(ours.get("a"), Some(&json!(4)));
    assert_eq!(ours.get("b"), Some(&json!(5)));
    assert!(json_object(std::iter::empty()).is_empty());
    // The order the object is written in is the order `collect` gives it.
    assert_eq!(Value::Object(ours).to_string(), Value::Object(pairs().collect()).to_string());
}
