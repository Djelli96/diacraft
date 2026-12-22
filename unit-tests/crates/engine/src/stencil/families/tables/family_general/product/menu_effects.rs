    for (family, stencil, _) in STENCIL_OF {
        for f in facts_of(family).iter().filter(|f| mine(f)) {
    let spec = find_master_in(find_stencil(stencil).unwrap(), f.id).unwrap();
    let rows = spec.catalog().map_or(&[][..], |c| c.actions);
    if rows.iter().all(|r| r.does.is_none()) {
    }
    let read = formulas(f);
    let mut s = session();
    let id = id_of(&drop_in(&mut s, stencil, f.name, 4.0, 4.0));
    let page = page(&s);
    for row in rows {
    let said = format!("{} {}", f.id, row.menu);
    if !matches!(row.invisible, Flag::Off) {
        let refused = s.execute("shape.run_action", &json!({"id": id, "page": page, "row": row.row})).map(|answer| answer.to_string());
        if !refused.as_ref().is_err_and(|e| e.to_string().contains("is not on the shape's menu")) {
    }
    let name = match does {
        Behaviour::Choose { cell: Local::User(name), .. }
        | Behaviour::Toggle { cell: Local::User(name) }
        | Behaviour::Step { cell: Local::User(name), .. } => name,
        Behaviour::Open(Dialog::ShapeData(fields)) => {
            let revision = s.revision();
        }
    };
    if !read.iter().any(|formula| formula.contains(&format!("User.{name}"))) {
    let changed = (after - before).abs() > 1e-9;
    if answer["changed"] != changed {
    let (want, tick) = match does {
        Behaviour::Choose { value: Literal::Bool(on), .. } => (Some(f64::from(u8::from(on))), Some(true)),
        Behaviour::Choose { value: Literal::Number(n), .. } => (Some(n), Some(true)),
        // A tick says the option is on, which for some items is the cell being off: it turns over with the cell.
        Behaviour::Toggle { .. } => (Some(1.0 - before), Some(!was_ticked)),
        _ => (None, None),
    };
    if want.is_some_and(|want| (after - want).abs() > 1e-9) || tick.is_some_and(|tick| tick != ticked) {
