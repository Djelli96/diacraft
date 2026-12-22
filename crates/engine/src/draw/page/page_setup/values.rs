    (v.is_finite() && v >= 0.0 && v <= f64::from(u32::MAX) && (v - v.round()).abs() < SAME).then(|| v.round() as u32)
}

