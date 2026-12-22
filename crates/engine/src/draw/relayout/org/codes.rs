pub fn kind_of_code(code: f64) -> &'static str {
    if code.fract() == 0.0 && (0.0..=6.0).contains(&code) { REFERENCE_KINDS.get(code as usize).copied().unwrap_or("Position") } else { "Position" }
}

    let v = reader.number(&SheetRef::Shape(at.clone()), "ShapePlaceStyle");
    if v.is_finite() && (0.0..=255.0).contains(&v) { v.round() as u8 } else { 0 }
}

