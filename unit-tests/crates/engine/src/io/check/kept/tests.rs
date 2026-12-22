use diacraft_doc::RawNode;

use super::*;

fn held(group: HeldGroup, attrs: &[(&str, &str)]) -> Held {
    Held { group, stamp: None, attrs: RawAttrs::from_pairs(attrs.iter().copied()), kept: Passthrough::new() }
}

fn meter() -> Meter {
    Meter::new(u64::MAX)
}

fn nodes(texts: &[&str]) -> Passthrough {
    Passthrough::from_nodes(texts.iter().map(|t| diacraft_doc::Placed { after: 0, node: RawNode::Text(std::sync::Arc::from(*t)) }).collect())
}

#[test]
fn attributes_that_are_in_the_file_with_more_beside_them_are_kept() {
    let before = RawAttrs::from_pairs([("a", "1")]);
    assert!(attrs_kept(&before, &RawAttrs::from_pairs([("b", "2"), ("a", "1")]), &meter()));
    assert!(!attrs_kept(&before, &RawAttrs::from_pairs([("a", "2")]), &meter()));
    assert!(!attrs_kept(&before, &RawAttrs::new(), &meter()));
    assert!(attrs_kept(&RawAttrs::new(), &RawAttrs::new(), &meter()));
}

#[test]
fn nodes_in_the_same_order_are_kept_in_linear_steps_and_in_another_order_are_paid_for_first() {
    let (before, after) = (nodes(&["a", "b", "c"]), nodes(&["a", "x", "b", "c"]));
    let linear = Meter::new(u64::MAX);
    assert!(nodes_kept(&before, &after, &linear));
    assert_eq!(linear.steps(), 7, "one pass over both lists");
    let shuffled = Meter::new(u64::MAX);
    assert!(nodes_kept(&before, &nodes(&["c", "b", "a"]), &shuffled), "in another order they are still kept");
    assert_eq!(shuffled.steps(), 6 + 9, "the pass, and then the product, charged before the matching");
    assert!(!nodes_kept(&before, &nodes(&["c", "b"]), &meter()));
}

#[test]
fn a_comparison_past_its_budget_answers_kept_and_leaves_the_walk_to_stop() {
    let meter = Meter::new(8);
    // The product of the two lists is more than the budget has left: no matching is done, and nothing is said to differ.
    assert!(nodes_kept(&nodes(&["a", "b", "c"]), &nodes(&["c", "b", "x"]), &meter));
    assert!(meter.exhausted());
    let meter = Meter::new(3);
    assert!(attrs_kept(&RawAttrs::from_pairs([("a", "1"), ("b", "2")]), &RawAttrs::from_pairs([("a", "9"), ("b", "2")]), &meter));
    assert!(meter.exhausted());
    assert_eq!(held_lost(&[held(HeldGroup::LineEnds, &[])], &vec![held(HeldGroup::Fill, &[]); 5], &Meter::new(2)), 0);
}

#[test]
fn a_held_value_is_in_the_file_once_for_each_time_it_was_held_and_is_told_by_its_group() {
    let line_end = held(HeldGroup::LineEnds, &[("draw:marker-start", "m1")]);
    let gradient = held(HeldGroup::Fill, &[("draw:fill", "gradient"), ("draw:fill-gradient-name", "g1")]);
    let hatch = held(HeldGroup::Fill, &[("draw:fill", "hatch")]);
    let twin = held(HeldGroup::Geometry, &[]);
    let m = meter();
    assert_eq!(held_lost(&[line_end.clone(), gradient.clone()], &[gradient.clone(), line_end.clone()], &m), 0);
    assert_eq!(
        held_lost(&[line_end.clone(), gradient.clone(), hatch], std::slice::from_ref(&line_end), &m),
        Class::Gradients.bit() | Class::StyleContent.bit()
    );
    assert_eq!(held_lost(&[twin.clone(), twin.clone()], std::slice::from_ref(&twin), &m), Class::Geometry.bit(), "two held, one back");
    assert_eq!(held_lost(&[line_end], &[], &m), Class::LineEnds.bit());
}

#[test]
fn only_a_held_value_that_spells_the_cells_is_passed_over_for_them() {
    for spelling in [
        held(HeldGroup::Frame, &[("svg:x1", "1cm"), ("svg:y2", "2cm")]),
        held(HeldGroup::Geometry, &[("svg:viewBox", "0 0 1 1"), ("svg:d", "M 0 0")]),
    ] {
        assert!(spells_the_cells(&spelling), "{spelling:?}");
    }
    for other in [
        held(HeldGroup::Frame, &[("draw:layer", "layout")]),
        held(HeldGroup::Frame, &[("svg:x", "1cm"), ("draw:layer", "layout")]),
        held(HeldGroup::Frame, &[]),
        held(HeldGroup::Geometry, &[("draw:corner-radius", "1cm")]),
        held(HeldGroup::Geometry, &[]),
        held(HeldGroup::Glue, &[("svg:x", "1cm")]),
    ] {
        assert!(!spells_the_cells(&other), "{other:?}");
    }
}
