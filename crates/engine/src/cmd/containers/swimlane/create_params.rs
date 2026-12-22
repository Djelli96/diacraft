    // With no `lanes`, as many lanes as titles, else as thicknesses, else three.
    let given = labels.len().max(thicknesses.len());
    let room = match dir {
        Dir::Down => setup.width,
        Dir::Across => setup.height,
    };
    let thick: Vec<f64> = thicknesses.iter().map(|t| t * k).collect();
    let above = s.id_floor(page);
    let follow = s.apply_theme_to_new_shapes();
