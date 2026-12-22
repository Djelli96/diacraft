    let nodes: Vec<_> = (0..n).map(|i| node(1.0 + (i % 5) as f64, 1.0 + (i % 3) as f64, (i * 7 % 50) as f64, (i * 13 % 50) as f64)).collect();
    let edges: Vec<(u32, u32)> = (1..n as u32).map(|i| ((i - 1) / 4, i)).collect();
