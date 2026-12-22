        let pose = own::pose_2d(sheet, &n.outer).ok_or(WriteError::Unsupported("a new shape whose frame is not numbers"))?;
        let (angle, flip) = turn_and_flips(sheet, &pose, n.outer_turn)?;
            .then(|| crate::extrusion::Extrusion::of(shown.as_deref().unwrap_or(sheet), None))
            .flatten();
        if let Some(made) = &extrusion {
            sides.clone_from(&made.colour);
            // The rows the path is written from are the ones the reader gives back only in its own forms; otherwise they are carried beside the path. (The geometry element a
            // shape of a file kept is its own outline, and gives back its own rows.)
            picture_bytes: None,
            expected: diacraft_doc::ShapeType::Shape,
        let mut kid = vec![(Ns::Svg, "viewBox"), (Ns::Draw, "type"), (Ns::Draw, "enhanced-path")];
        let mut mirrors = String::new();
                kid.push((Ns::Draw, local));
            }
        }
        // The text's own turn in the model (`TxtAngle`, radians) is the file's turn in degrees, minus it beside one mirror and half a turn more with `FlipY`
        // half turn of `FlipY` alone, a title turned a quarter on a container's strip stacked its letters in a column.
        let text_turn = own::cell_number(sheet, "TxtAngle")
            .map(f64::to_degrees)
            .filter(|t| t.is_finite())
            .ok_or(WriteError::Unsupported("a new shape whose text turn is not a number"))?;
            kid.push((Ns::Draw, "glue-points"));
            if let Some(ways) = ways {
    n: &NewShape,
    diff: &PageDiff,
    pfx: &Pfx,
    (id, z): (Option<&str>, Option<i64>),
    tc: &TierCtx<'_>,
