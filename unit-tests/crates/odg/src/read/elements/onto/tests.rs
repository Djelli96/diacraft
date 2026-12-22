use super::*;

fn seen<'t>(key: usize, ends: [At; 2], names: [Option<&'t str>; 2]) -> Seen<'t> {
    Seen { key, ends, names, plain: true }
}

fn named<'t>(list: &[(&'t str, usize)]) -> HashMap<&'t str, usize> {
    list.iter().copied().collect()
}

#[test]
fn an_end_at_the_middle_of_a_connector_takes_its_first_standard_row_and_one_off_it_adds_a_row() {
    // C1 from (0.5, 2) to (4, 2) inches; C2's end at its middle, C3's off it, and C4's at the place C3's row was added at.
    let c1 = seen(1, [(0.5, 2.0), (4.0, 2.0)], [None, None]);
    let c2 = seen(2, [(1.0, 5.0), (2.25, 2.0)], [None, Some("c1")]);
    let c3 = seen(3, [(1.0, 6.0), (3.0, 3.0)], [None, Some("c1")]);
    let c4 = seen(4, [(1.0, 7.0), (3.0, 3.0)], [None, Some("c1")]);
    let c5 = seen(5, [(0.5, 2.0), (1.0, 1.0)], [Some("c1"), None]);
    let found = resolve(&[c1, c2, c3, c4, c5], &named(&[("c1", 1)]), |key| u32::try_from(key).ok());
    assert_eq!(found.assigned.get(&(2, false)), Some(&Row { target: 1, row: 0 }), "the middle is the top point");
    assert_eq!(found.assigned.get(&(3, false)), Some(&Row { target: 1, row: 4 }), "the first row added");
    assert_eq!(found.assigned.get(&(4, false)), Some(&Row { target: 1, row: 4 }), "a second end at the same place takes it");
    assert_eq!(found.assigned.get(&(5, true)), Some(&Row { target: 1, row: 1 }), "the begin is the left point");
    assert_eq!(found.rows.get(&1), Some(&vec![(3.0, 3.0)]));
    assert!(found.free.is_empty());
}

#[test]
fn the_rows_one_connector_is_given_are_found_by_place_and_stop_at_the_most() {
    let mut list = vec![seen(1, [(0.5, 2.0), (4.0, 2.0)], [None, None])];
    // MOST_ROWS + 10 ends at places of their own, then one at the place of the first added row.
    for i in 0..(MOST_ROWS + 10) {
        list.push(seen(i + 2, [(0.0, 0.0), (1.0 + i as f64 * 1.0e-3, 3.0)], [None, Some("c1")]));
    }
    list.push(seen(MOST_ROWS + 12, [(0.0, 0.0), (1.0, 3.0)], [None, Some("c1")]));
    let found = resolve(&list, &named(&[("c1", 1)]), |key| u32::try_from(key).ok());
    assert_eq!(found.rows.get(&1).map(Vec::len), Some(MOST_ROWS));
    assert_eq!(found.assigned.get(&(2, false)), Some(&Row { target: 1, row: 4 }));
    let last = found.assigned.get(&(MOST_ROWS + 12, false));
    assert_eq!(last, Some(&Row { target: 1, row: 4 }), "an end at the place of a row takes it, however many rows there are: {last:?}");
    assert!(!found.assigned.contains_key(&(MOST_ROWS + 11, false)), "an end past the most is left whole");
}

#[test]
fn ends_that_hang_on_each_other_round_a_ring_are_free() {
    let a = seen(1, [(0.0, 0.0), (1.0, 0.0)], [None, Some("b")]);
    let b = seen(2, [(0.0, 1.0), (1.0, 1.0)], [None, Some("a")]);
    let c = seen(3, [(0.0, 2.0), (1.0, 2.0)], [None, Some("a")]);
    let found = resolve(&[a, b, c], &named(&[("a", 1), ("b", 2)]), |key| u32::try_from(key).ok());
    assert!(found.free.contains(&(1, false)) && found.free.contains(&(2, false)), "{found:?}");
    assert!(!found.assigned.contains_key(&(1, false)) && !found.assigned.contains_key(&(2, false)));
    assert!(found.assigned.contains_key(&(3, false)), "a connector that only hangs on the ring is glued: {found:?}");
}

/// The connector `k` of 1 to `n`, named `c{k}`, begins at its neighbour `c{k + 1}` and ends at `c1`, on the begin and the end of the line they all lie on.
fn chain_onto_the_first<'t>(n: usize, names: &'t [String]) -> Vec<Seen<'t>> {
    (1..=n)
        .map(|k| {
            let next = names.get(k).map(String::as_str);
            seen(k, [(0.0, 0.0), (1.0, 0.0)], [next, names.first().map(String::as_str)])
        })
        .collect()
}

#[test]
fn a_chain_of_connectors_whose_other_ends_name_the_first_is_searched_in_steps_linear_in_the_chain() {
    let n = 20_000;
    let names: Vec<String> = (1..=n).map(|k| format!("c{k}")).collect();
    let list = chain_onto_the_first(n, &names);
    let by_name: HashMap<&str, usize> = names.iter().enumerate().map(|(i, name)| (name.as_str(), i + 1)).collect();
    let found = resolve(&list, &by_name, |key| u32::try_from(key).ok());
    // Each connector is entered and closed once and each of its two edges followed once.
    assert!(found.steps >= n as u64 && found.steps <= 4 * n as u64, "{} steps for {n} connectors", found.steps);
    // Every end of the chain but the first connector's own (which names itself) is on the one ring.
    assert!(found.assigned.is_empty(), "{} ends still glued", found.assigned.len());
    assert_eq!(found.free.len(), 2 * (n - 1));
}

#[test]
fn ends_that_name_each_other_round_two_rings_that_share_a_connector_are_all_free_whatever_the_order() {
    // A names B and C, B names A and C names B: A, B and C reach one another, but a walk that follows A's first end into B and back finds only A and B.
    let a = seen(1, [(0.0, 0.0), (1.0, 0.0)], [Some("b"), Some("c")]);
    let b = seen(2, [(0.0, 1.0), (1.0, 1.0)], [None, Some("a")]);
    let c = seen(3, [(0.0, 2.0), (1.0, 2.0)], [None, Some("b")]);
    let names = named(&[("a", 1), ("b", 2), ("c", 3)]);
    let found = resolve(&[a.clone(), b.clone(), c.clone()], &names, |key| u32::try_from(key).ok());
    for end in [(1, true), (1, false), (2, false), (3, false)] {
        assert!(found.free.contains(&end), "the end {end:?} is free: {found:?}");
    }
    assert!(found.assigned.is_empty(), "{found:?}");
    // The same connectors in any other order of the file give the same ends.
    for order in [[&c, &b, &a], [&b, &c, &a], [&b, &a, &c]] {
        let list: Vec<Seen<'_>> = order.iter().map(|&s| s.clone()).collect();
        let again = resolve(&list, &names, |key| u32::try_from(key).ok());
        assert_eq!(again.free, found.free);
    }
}

#[test]
fn an_end_from_one_ring_to_another_stays_glued() {
    // A names B and C; B names A; C names B and D; D names E; E names D.
    let a = seen(1, [(0.0, 0.0), (1.0, 0.0)], [Some("b"), Some("c")]);
    let b = seen(2, [(0.0, 1.0), (1.0, 1.0)], [None, Some("a")]);
    let c = seen(3, [(0.0, 2.0), (1.0, 2.0)], [Some("b"), Some("d")]);
    let d = seen(4, [(0.0, 3.0), (1.0, 3.0)], [None, Some("e")]);
    let e = seen(5, [(0.0, 4.0), (1.0, 4.0)], [None, Some("d")]);
    let names = named(&[("a", 1), ("b", 2), ("c", 3), ("d", 4), ("e", 5)]);
    let found = resolve(&[a, b, c, d, e], &names, |key| u32::try_from(key).ok());
    let inside = [(1, true), (1, false), (2, false), (3, true), (4, false), (5, false)];
    let want: HashSet<(usize, bool)> = inside.into_iter().collect();
    assert_eq!(found.free, want, "{found:?}");
    assert!(found.assigned.contains_key(&(3, false)), "C's end on D stays glued: {found:?}");
    assert_eq!(found.assigned.len(), 1, "{found:?}");
}

#[test]
fn a_ring_of_a_great_many_connectors_is_found_with_no_recursion_and_in_linear_steps() {
    let n = 200_000;
    let edges: HashMap<usize, Vec<usize>> = (0..n).map(|k| (k, vec![(k + 1) % n])).collect();
    let found = on_a_ring(&edges);
    assert_eq!(found.on.len(), n);
    assert!(found.steps <= 3 * n as u64, "{} steps", found.steps);
    // The same chain with the closing edge missing has no ring.
    let open: HashMap<usize, Vec<usize>> = (0..n - 1).map(|k| (k, vec![k + 1])).collect();
    let found = on_a_ring(&open);
    assert!(found.on.is_empty() && found.steps <= 3 * n as u64);
}

#[test]
fn the_connectors_on_a_ring_are_those_that_reach_themselves_in_every_graph_of_four_connectors() {
    // Every set of edges among four connectors, an edge to itself too: 65,536 graphs, each against the transitive closure.
    const N: usize = 4;
    let key = |i: usize| 10 + 7 * i;
    for bits in 0u32..(1 << (N * N)) {
        let has = |from: usize, to: usize| bits >> (from * N + to) & 1 == 1;
        let mut edges: HashMap<usize, Vec<usize>> = HashMap::new();
        let mut count = 0u64;
        for from in 0..N {
            let list: Vec<usize> = (0..N).filter(|&to| has(from, to)).map(key).collect();
            count += list.len() as u64;
            if !list.is_empty() {
                edges.insert(key(from), list);
            }
        }
        let mut reach = [[false; N]; N];
        for (from, row) in reach.iter_mut().enumerate() {
            for (to, cell) in row.iter_mut().enumerate() {
                *cell = has(from, to);
            }
        }
        for via in 0..N {
            for from in 0..N {
                for to in 0..N {
                    reach[from][to] |= reach[from][via] && reach[via][to];
                }
            }
        }
        let want: HashSet<usize> = (0..N).filter(|&i| reach[i][i]).map(key).collect();
        let found = on_a_ring(&edges);
        let got: HashSet<usize> = found.on.keys().copied().collect();
        assert_eq!(got, want, "edges {edges:?}");
        assert!(found.steps <= 2 * N as u64 + count, "{} steps for {edges:?}", found.steps);
    }
}

#[test]
fn a_connector_is_not_its_own_target_and_one_that_is_not_plain_is_no_target() {
    let mut turned = seen(2, [(0.0, 0.0), (2.0, 0.0)], [None, None]);
    turned.plain = false;
    let own = seen(1, [(0.0, 0.0), (1.0, 0.0)], [None, Some("a")]);
    let onto_turned = seen(3, [(0.0, 1.0), (1.0, 1.0)], [None, Some("t")]);
    let found = resolve(&[own, turned, onto_turned], &named(&[("a", 1), ("t", 2)]), |key| u32::try_from(key).ok());
    assert!(found.assigned.is_empty(), "{found:?}");
}
