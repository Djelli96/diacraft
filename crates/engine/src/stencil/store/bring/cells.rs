    if !matches!(cell.formula, FormulaSlot::Absent) {
        return None;
    }
    let n = cell.value.as_ref()?.number()?;
    (n.is_finite() && n.fract() == 0.0 && (24.0..1.0e9).contains(&n)).then_some(n as u32)
}

/// Whether a formula calls `USE(`: not as the tail of a longer name.
    let b = source.as_bytes();
    b.windows(4).enumerate().any(|(i, w)| {
        w.eq_ignore_ascii_case(b"USE(") && !i.checked_sub(1).and_then(|p| b.get(p)).is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'_')
    })
}

