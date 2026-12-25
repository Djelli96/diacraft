use std::collections::BTreeSet;

use super::*;

/// `n` boxes of sides 1 to 12 placed by a fixed generator, on a grid coarse enough that many edges are alike.
fn boxes(n: usize, seed: u64) -> Vec<Rect> {
    let mut state = seed;
    let mut next = move |below: u64| {
        state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        f64::from(u32::try_from((state >> 33) % below).unwrap_or(0))
    };
    (0..n)
        .map(|_| {
            let (x, y) = (next(100), next(100));
            Rect::new(x, y, x + 1.0 + next(12), y + 1.0 + next(12))
        })
        .collect()
}

fn found(boxes: &[Rect], budget: &RowBudget) -> Option<Vec<(usize, usize)>> {
    let mut pairs = Vec::new();
    for_each_touching(boxes, budget, |i, j| {
        pairs.push((i, j));
        Some(())
    })?;
    pairs.sort_unstable();
    Some(pairs)
}

#[test]
fn the_sweep_finds_the_pairs_that_looking_at_every_pair_finds() {
    for (n, seed) in [(0, 1), (1, 2), (2, 3), (17, 4), (300, 5), (1_000, 6)] {
        let boxes = boxes(n, seed);
        let mut all = BTreeSet::new();
        for (j, b) in boxes.iter().enumerate() {
            for (i, a) in boxes.iter().enumerate().take(j) {
                if a.x0 <= b.x1 && b.x0 <= a.x1 && a.y0 <= b.y1 && b.y0 <= a.y1 {
                    all.insert((i, j));
                }
            }
        }
        assert_eq!(found(&boxes, &RowBudget::new(0)), Some(all.into_iter().collect()), "{n} boxes of seed {seed}");
    }
}

#[test]
fn a_spent_budget_stops_the_search_and_so_does_the_pair() {
    let boxes: Vec<Rect> = (0..3_000).map(|k| Rect::new(0.0, 0.0, f64::from(k) + 1.0, 1.0)).collect();
    let budget = RowBudget::new(0);
    assert_eq!(found(&boxes, &budget), None, "4,498,500 pairs and their search are more than a budget of 8,000,000 gives");
    assert_eq!(for_each_touching(&boxes, &RowBudget::new(0), |_, _| None), None);
}
