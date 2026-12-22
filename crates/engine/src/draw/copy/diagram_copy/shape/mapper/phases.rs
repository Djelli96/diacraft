    let mut picture_line_only = false;
    if let Some((foreign, media)) = media {
        if foreign.attr("ForeignType") == Some("Object") {
            Some(address) => {
                style.push(("shape", "image".to_owned()));
                style.push(("imageAspect", "0".to_owned()));
                style.push(("image", address.to_string()));
            }
            None => {
                style.push(("rounded", "0".to_owned()));
                picture_line_only = true;
            }
        }
    if turn.abs() > 1e-9 {
        style.push(("rotation", number((-turn).to_degrees().rem_euclid(360.0))));
    }
    for (flip, key) in [(flip_x, "flipH"), (flip_y, "flipV")] {
        if flip {
            style.push((key, "1".to_owned()));
        }
    }
    if !group {
        if picture_line_only {
            style.push(("fillColor", "none".to_owned()));
            if master_drawn {
                // A library shape drawn as a master goes back as draw.io's own shape, which draws the fill and the line the cells give, whatever DiaCraft's outline leaves unfilled (S-R52).
            } else if sections.is_empty() && !cut {
                style.push(("fillColor", "none".to_owned()));
            } else {
        if !tail.iter().any(|(key, _)| *key == "whiteSpace") {
            style.push(("whiteSpace", "wrap".to_owned()));
        }
        style.extend_from_slice(tail);
    }
