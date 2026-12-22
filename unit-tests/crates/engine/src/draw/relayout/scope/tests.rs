use super::*;

fn set(ids: &[u32]) -> HashSet<u32> {
    ids.iter().copied().collect()
}

#[test]
fn the_chains_of_a_selection_are_every_shape_joined_to_it_directly_or_through_others() {
    // 1-2-3 and 4-5 are two chains, 6 is joined to nothing; 3 is joined to 1 too, so the walk meets a shape it has seen.
    let pairs = [(1, 2), (2, 3), (3, 1), (4, 5)];
    assert_eq!(chains(&pairs, &set(&[2])), set(&[1, 2, 3]));
    assert_eq!(chains(&pairs, &set(&[2, 5])), set(&[1, 2, 3, 4, 5]));
    assert_eq!(chains(&pairs, &set(&[5, 6])), set(&[4, 5]), "a loose shape selected is not part of a chain");
    assert!(chains(&pairs, &set(&[6, 7])).is_empty(), "no shape selected is joined");
    assert!(chains(&[], &set(&[1])).is_empty());
}
