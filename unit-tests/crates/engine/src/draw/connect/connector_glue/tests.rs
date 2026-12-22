fn follow(edges: &[(u32, u32)]) -> Follow {
    let (mut on, mut from): (HashMap<u32, Vec<u32>>, HashMap<u32, Vec<u32>>) = (HashMap::new(), HashMap::new());
    for (connector, target) in edges {
        on.entry(*target).or_default().push(*connector);
        from.entry(*connector).or_default().push(*target);
    }
    Follow { on, from, changed: BTreeSet::new(), done: HashSet::new(), affected: HashSet::new(), routed_ends: HashMap::new() }
}

fn to_route(ids: &[u32]) -> Vec<ToRoute> {
    ids.iter().map(|id| ToRoute { id: *id, check: false, was: None }).collect()
}

fn ids(list: &[ToRoute]) -> Vec<u32> {
    list.iter().map(|next| next.id).collect()
}

#[test]
fn a_connector_waits_for_the_connector_it_is_glued_to_and_a_ring_goes_together() {
    // 3 is glued to 2, which is glued to 1.
    let chain = follow(&[(3, 2), (2, 1)]);
    let (ready, later) = chain.split(to_route(&[1, 2, 3]));
    assert_eq!((ids(&ready), ids(&later)), (vec![1], vec![2, 3]));
    let (ready, later) = chain.split(to_route(&[2, 3]));
    assert_eq!((ids(&ready), ids(&later)), (vec![2], vec![3]), "1 is not pending: 2 does not wait");
    // 1 and 2 are glued to each other: neither could go first, so both go.
    let ring = follow(&[(1, 2), (2, 1)]);
    let (ready, later) = ring.split(to_route(&[1, 2]));
    assert_eq!((ids(&ready), ids(&later)), (vec![1, 2], Vec::<u32>::new()));
    // A connector glued to a box has nothing to wait for.
    let plain = follow(&[(5, 9)]);
    let (ready, later) = plain.split(to_route(&[5]));
    assert_eq!((ids(&ready), ids(&later)), (vec![5], Vec::<u32>::new()));
}

#[test]
fn the_followers_of_a_target_are_the_connectors_not_done_that_have_an_end_on_it() {
    let mut chain = follow(&[(3, 2), (2, 1), (4, 1)]);
    let targets: BTreeSet<u32> = [1].into_iter().collect();
    let none = BTreeSet::new();
    assert_eq!(chain.followers_of(&targets, &none).into_iter().collect::<Vec<_>>(), vec![2, 4]);
    chain.done.insert(4);
    assert_eq!(chain.followers_of(&targets, &none).into_iter().collect::<Vec<_>>(), vec![2]);
    // A follower routed already is routed again when the rows of the shape it is on were written after.
    assert_eq!(chain.followers_of(&targets, &targets).into_iter().collect::<Vec<_>>(), vec![2, 4]);
    assert!(chain.followers_of(&BTreeSet::new(), &none).is_empty());
}

    page.shapes = ShapeList::from_vec(shapes.into_iter().map(Arc::new).collect());
    page.connects = Connects::from_vec(rows);
    doc
}

