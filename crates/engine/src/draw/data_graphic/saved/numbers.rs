    let n = diacraft_calc::parse_decimal(text.trim())?;
    (n.fract() == 0.0 && n >= 1.0 && n <= f64::from(MAX_NUMBER)).then_some(n as u32)
}

/// A point `PNT(horizontal, vertical)` in the values.
    let inner = text.trim().strip_prefix("PNT(")?.strip_suffix(')')?;
    let (h, v) = inner.split_once(',')?;
    let value = |t: &str| {
        let n = diacraft_calc::parse_decimal(t.trim())?;
        (n.fract() == 0.0 && (0.0..=6.0).contains(&n)).then_some(n as u64)
    };
    Some(Position { horizontal: Horizontal::from_value(value(h)?)?, vertical: Vertical::from_value(value(v)?)? })
}

