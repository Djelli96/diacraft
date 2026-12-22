    let v = reader.number(sheet, name);
    if v.is_finite() && (0.0..=255.0).contains(&v) { v.round() as u8 } else { 0 }
