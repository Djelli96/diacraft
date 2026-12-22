use super::*;

fn el(name: &str, attrs: &[(&str, &str)], children: Vec<Node>) -> El {
    El { name: name.to_owned(), attrs: attrs.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect(), children }
}

#[test]
fn an_allocation_is_its_bytes_and_twenty_four_more_rounded_up_to_sixteen_and_never_under_thirty_two() {
    assert_eq!((heap(0), heap(1), heap(8), heap(9), heap(24), heap(25), heap(40), heap(41), heap(1160)), (32, 32, 32, 48, 48, 64, 64, 80, 1184));
    // An `Arc<str>` holds its two counts in front of the text.
    assert_eq!((arc_str(0), arc_str(8), arc_str(9), arc_str(1_000_000)), (48, 48, 64, 1_000_048));
    // Sixteen above glibc's chunk, the request and 8 rounded up to 16, for every request past what the least chunk holds: the law's 24 bytes an allocation.
    for n in 9..2_000 {
        assert_eq!(block(n), chunk(n) as u64 + 16, "{n}");
        assert!(block(n) >= n as u64 + 24, "{n}");
    }
    // A length that cannot be held does not wrap.
    assert!(arc_str(usize::MAX) > 0 && heap(usize::MAX) > 0);
}

#[test]
fn a_map_of_cells_is_one_leaf_to_eleven_then_five_a_leaf_with_an_inner_node_over_every_six() {
    assert_eq!(cells_map_bytes(0), 0);
    for n in 1..=11 {
        assert_eq!(cells_map_bytes(n), CELLS_LEAF_PRICE, "{n}");
    }
    // 12 to 15 cells: three leaves at the worst, and the node over them.
    for n in 12..=15 {
        assert_eq!(cells_map_bytes(n), 3 * CELLS_LEAF_PRICE + CELLS_INNER_PRICE, "{n}");
    }
    assert_eq!(cells_map_bytes(16), 4 * CELLS_LEAF_PRICE + CELLS_INNER_PRICE);
    // Seven leaves need two inner nodes and a root over them.
    assert_eq!(cells_map_bytes(31), 7 * CELLS_LEAF_PRICE + 2 * CELLS_INNER_PRICE + CELLS_INNER_PRICE);
    // What a cell adds is the difference, and the differences sum to the whole.
    assert_eq!((cell_node_bytes(0), cell_node_bytes(1), cell_node_bytes(10)), (CELLS_LEAF_PRICE, 0, 0));
    assert_eq!(cell_node_bytes(11), 2 * CELLS_LEAF_PRICE + CELLS_INNER_PRICE);
    assert_eq!((0..100).map(cell_node_bytes).sum::<u64>(), cells_map_bytes(100));
    // A count that cannot be held does not wrap.
    assert!(cells_map_bytes(usize::MAX) > 0);
}

#[test]
fn an_attribute_kept_is_the_growth_of_the_list_and_the_two_names() {
    assert_eq!(raw_attr_bytes(0, 1, 2), push_bytes(0, PAIR_BYTES) + arc_str(1) + arc_str(2));
    // Room for four at the first, and twice as much at the fifth.
    assert_eq!(push_bytes(3, PAIR_BYTES), 0);
    assert!(raw_attr_bytes(4, 1, 1) > raw_attr_bytes(3, 1, 1));
}

#[test]
fn what_keeping_an_element_costs_is_its_name_its_attributes_its_list_of_children_and_everything_in_it() {
    // `<a/>`: its name, and nothing else (its slot is the list's).
    assert_eq!(kept_bytes(&el("a", &[], vec![])), arc_str(1));
    // One attribute: the `Arc` and the list made whole for it, and each of its two names.
    let attr = block(16 + 24) + heap(PAIR_BYTES) + arc_str(1) + arc_str(2);
    assert_eq!(kept_bytes(&el("a", &[("k", "vv")], vec![])), arc_str(1) + attr);
    // Children: the list made whole for them, and what each holds (a text, a comment, an instruction).
    let kids = vec![Node::Text("abc".into()), Node::Comment("c".into()), Node::Pi { target: "t".into(), data: "dd".into() }];
    let inside = arc_str(3) + arc_str(1) + arc_str(1) + arc_str(2);
    assert_eq!(kept_bytes(&el("a", &[], kids)), arc_str(1) + children_bytes(3) + inside);
    // An element in an element is kept in the same walk, and so is one that is deep.
    let deep = el("a", &[], vec![Node::El(el("bb", &[], vec![Node::El(el("c", &[], vec![]))]))]);
    assert_eq!(kept_bytes(&deep), arc_str(1) + children_bytes(1) + arc_str(2) + children_bytes(1) + arc_str(1));
}

#[test]
fn the_place_of_a_kept_node_is_the_growth_of_the_list_that_holds_it() {
    let a = el("a", &[], vec![]);
    for have in [0usize, 1, 3, 4, 8] {
        assert_eq!(kept_element_bytes(have, &a), push_bytes(have, PLACED_BYTES) + kept_bytes(&a), "{have}");
        assert_eq!(kept_other_bytes(have, &Node::Text("xy".into())), push_bytes(have, PLACED_BYTES) + arc_str(2), "{have}");
    }
    assert_eq!(kept_other_bytes(0, &Node::CData("xy".into())), kept_other_bytes(0, &Node::Text("xy".into())));
    assert_eq!(kept_other_bytes(0, &Node::Comment("xy".into())), kept_other_bytes(0, &Node::Text("xy".into())));
    assert_eq!(kept_other_bytes(0, &Node::Pi { target: "a".into(), data: "b".into() }), push_bytes(0, PLACED_BYTES) + 2 * arc_str(1));
}

#[test]
fn a_formula_node_is_charged_with_the_margin_in_the_byte_budget_and_nothing_wraps() {
    assert_eq!(formula_node_bytes(), FORMULA_NODE_BYTES + FORMULA_NODE_BYTES / 8 * MODEL_MARGIN_EIGHTHS);
    assert_eq!(formula_node_bytes(), 144);
}

#[test]
fn a_very_deep_element_is_walked_without_recursion() {
    let mut node = el("z", &[], vec![]);
    for _ in 0..100_000 {
        node = el("z", &[], vec![Node::El(node)]);
    }
    assert_eq!(kept_bytes(&node), 100_001 * arc_str(1) + 100_000 * children_bytes(1));
    // Taking the tree apart without recursion too, as the container's own does not: leave the leak of the walk to the test's end.
    std::mem::forget(node);
}

#[test]
fn a_price_charged_with_its_margin_is_at_least_the_count_it_is_made_for() {
    for count in (0..5_000u64).chain([1_344, 1_440, 1 << 40]) {
        assert!(with_margin(priced_for(count)) >= count, "{count}");
        // And it is a price and not the count itself: the margin is not paid twice.
        assert!(priced_for(count) <= count, "{count}");
    }
    assert_eq!((priced_for(0), priced_for(81), priced_for(1_344), priced_for(1_440)), (0, 72, 1_195, 1_280));
    assert_eq!((CELLS_LEAF_PRICE, CELLS_INNER_PRICE), (1_195, 1_280));
    assert!(priced_for(u64::MAX) > 0, "a count that cannot be held does not wrap");
}

#[test]
fn a_count_past_an_eighth_of_the_largest_number_is_priced_so_that_its_charge_covers_it() {
    // Kani's counterexample, 2^61 + 2: eight times the count was no number, the product saturated before it was divided, and the charge was one byte short.
    for count in [(1u64 << 61) + 2, u64::MAX / 8 + 1, u64::MAX / 9 * 8 + 7, u64::MAX - 1, u64::MAX] {
        let price = priced_for(count);
        assert!(with_margin(price) >= count, "{count}");
        assert!(price <= count, "{count}");
        // Eight ninths of the count rounded up, exactly: 9 p - 8 c is from 0 to 8.
        let (p, c) = (u128::from(price), u128::from(count));
        assert!(9 * p >= 8 * c && 9 * p < 8 * c + 9, "{count}");
    }
    // Up to an eighth of the largest number, the price is eight times the count over nine, rounded up, as before.
    for count in [u64::MAX / 8, u64::MAX / 8 - 1, 1 << 40, 9_000_000_001] {
        assert_eq!(priced_for(count), (count * 8).div_ceil(9), "{count}");
    }
}

#[test]
fn a_cell_of_the_first_leaf_is_priced_at_least_what_the_engines_count_gives_it() {
    // The element of a cell (80 bytes) and its characters, with the margin: the charge is not under it.
    for chars in [0usize, 1, 5, 40, 1_000] {
        assert!(with_margin(cell_floor(chars)) >= element_bytes(el::CELL) + chars as u64, "{chars}");
    }
    assert_eq!(cell_floor(1), 72);
}

#[test]
fn the_list_of_the_children_of_a_kept_element_is_charged_at_least_the_room_the_engines_count_gives_it() {
    // Room for four at the first child, which the list made whole does not hold: the count of the model is the figure.
    for n in 1..=40usize {
        assert!(with_margin(children_bytes(n)) >= vec_bytes(n, RAW_NODE_BYTES), "{n}");
        assert!(children_bytes(n) >= heap(n * RAW_NODE_BYTES), "{n}");
    }
    assert_eq!(children_bytes(1), priced_for(vec_bytes(1, RAW_NODE_BYTES)));
    assert!(children_bytes(usize::MAX) > 0, "a count that cannot be held does not wrap");
}
