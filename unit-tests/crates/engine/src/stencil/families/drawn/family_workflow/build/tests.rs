    match drawn(def) {
        Some((parts, canvas)) if matches!(def.kind, Kind::Relief(_)) => relief_layers(&parts, canvas, def.mm).0.len(),
        Some((parts, canvas)) => flat_layers(&parts, canvas, def.mm).0.len(),
        None => 0,
    }
}

