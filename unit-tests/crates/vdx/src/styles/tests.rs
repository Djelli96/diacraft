use super::*;

/// Links every place to the one named, in order: the places whose link would have closed a circle.
fn closing(links: &[usize]) -> Vec<usize> {
    let mut up: Vec<usize> = (0..links.len()).collect();
    links.iter().enumerate().filter(|(from, to)| !link(&mut up, *from, **to)).map(|(from, _)| from).collect()
}

#[test]
fn only_the_link_that_closes_a_circle_is_refused() {
    // Place 0 is the root, whose link to itself is refused and is nobody's loss.
    assert_eq!(closing(&[0, 0, 1, 2]), [0], "a chain");
    assert_eq!(closing(&[0, 2, 1]), [0, 2], "two that name each other: the later one");
    assert_eq!(closing(&[0, 2, 3, 1, 1]), [0, 3], "a circle of three, and one that hangs from it");
    assert_eq!(closing(&[0, 1]), [0, 1], "one that names itself");
}

/// A chain longer than any walk of the model, closed at its end: found however long it is.
#[test]
fn a_long_circle_is_found_at_its_last_link() {
    let n = 5_000;
    let links: Vec<usize> = (0..n)
        .map(|at| {
            if at == 0 {
                0
            } else if at + 1 == n {
                1
            } else {
                at + 1
            }
        })
        .collect();
    assert_eq!(closing(&links), [0, n - 1]);
}
