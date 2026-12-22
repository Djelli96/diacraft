    if let Some(colour) = colour(reader, sheet, addr) {
        return Some(colour);
    }
    reader.resolver().resolve(sheet, addr)?.value.cell.and_then(|c| c.value.as_ref())?;
    match diacraft_render::read_cell(reader.doc(), sheet, addr) {
        diacraft_render::CellValue::Color(c) => Some(format!("#{:02X}{:02X}{:02X}", c.r, c.g, c.b)),
        diacraft_render::CellValue::Num(n) if n.is_finite() && (0.0..1.0e9).contains(&n) => {
            reader.doc().color(n.round() as i64).map(|c| format!("#{:02X}{:02X}{:02X}", c.r, c.g, c.b))
        }
        _ => None,
    }
}

    let Some(Ok(rows)) = reader.resolver().effective_rows_within(sheet, &SectionKey::new("FillGradient", None), 100) else { return Vec::new() };
    let mut stops: Vec<(f64, String)> = rows
        .iter()
        .filter_map(|row| {
            let addr = |name: &str| CellAddr::in_row("FillGradient", None, row.key.clone(), name);
            let position = reader.addr_number(sheet, &addr("GradientStopPosition"));
            paint_at(reader, sheet, &addr("GradientStopColor")).map(|c| (if position.is_finite() { position } else { 0.0 }, c))
        })
        .collect();
    stops.shared_sort_by(|a, b| a.0.total_cmp(&b.0));
    stops.into_iter().map(|s| s.1).collect()
}

