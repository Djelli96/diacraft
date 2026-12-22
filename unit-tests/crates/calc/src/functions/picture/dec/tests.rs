    let value = x;
    let mut best = (value.round() as u64, 1u64);
    let mut best_gap = f64::INFINITY;
    for d in 1..=max_den {
        let n = (value * d as f64).round();
        let gap = (value - n / d as f64).abs();
        if gap < best_gap - 1e-12 {
            best_gap = gap;
            best = (n as u64, d);
        }
    }
    best
