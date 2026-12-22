    let held = shapes.ordinal_map().len();
    work.order_steps = work.order_steps.saturating_add(held as u64);
    work.charge_steps(held.saturating_mul(2))?;
    let ids: HashMap<u32, u32> = shapes.ordinal_map().iter().map(|(id, o)| (*o, *id)).collect();
    let mut stack: Vec<&Arc<Shape>> = page.shapes.iter().collect();
    while let Some(shape) = stack.pop() {
        by_id.entry(shape.id).or_insert(&**shape);
        stack.extend(shape.children.iter());
    }
    work.charge_steps(page.connects.len())?;
    let set = page
        .connects
        .iter()
        .map(|c| {
