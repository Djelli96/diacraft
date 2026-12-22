    let attrs = intern(r, shared, &pairs)?;
    out.push(Held { group: value.group(), stamp: value.stamp(sheet), attrs, kept });
    Ok(())
    // A 1-D shape's ends as written, with the transform when it has one (every segment, since the model writer judges a connector's route by them).
    if src.one_d {
        let pairs = pairs_read(r, a, &[(Ns::Svg, "x1"), (Ns::Svg, "y1"), (Ns::Svg, "x2"), (Ns::Svg, "y2"), (Ns::Draw, "transform")]);
    }
    if src.transform && !src.one_d && src.kind != Kindof::Group {
        let pairs = pairs_read(r, a, &[(Ns::Svg, "x"), (Ns::Svg, "y"), (Ns::Svg, "width"), (Ns::Svg, "height"), (Ns::Draw, "transform")]);
    }
    let has = |ns: Ns, local: &str| a.peek(ns, local).is_some();
    let centred = match src.kind {
        Kindof::Circle => has(Ns::Svg, "cx") && has(Ns::Svg, "cy") && has(Ns::Svg, "r"),
        Kindof::Ellipse => has(Ns::Svg, "cx") && has(Ns::Svg, "cy") && has(Ns::Svg, "rx") && has(Ns::Svg, "ry"),
        _ => false,
    };
    if centred {
        let pairs = pairs_read(r, a, &[(Ns::Svg, "cx"), (Ns::Svg, "cy"), (Ns::Svg, "r"), (Ns::Svg, "rx"), (Ns::Svg, "ry")]);
    }
    match src.kind {
        Kindof::Custom if src.enhanced_geometry && !src.geometry_carried => {
            if let Some(says) = src.extrusion {
                let parts = crate::extrusion::parts_digest(sheet);
            }
        }
        Kindof::Connector => {
            if let Some(route) =
                pairs_non_empty(pairs_of(a, &[(Ns::Svg, "d"), (Ns::Svg, "viewBox"), (Ns::Draw, "line-skew")])).filter(|_| !src.geometry_carried)
            {
            }
            // The type, or its absence: an empty value says the element wrote none.
        }
        Kindof::Rect | Kindof::Circle | Kindof::Ellipse | Kindof::RegularPolygon => {
            if src.kind == Kindof::Rect
                && let Some(radii) = pairs_non_empty(pairs_of(a, &[(Ns::Draw, "corner-radius"), (Ns::Svg, "rx"), (Ns::Svg, "ry")]))
            {
            }
        }
        Kindof::Polyline | Kindof::Polygon => {
            if let Some(view_box) = pairs_non_empty(pairs_of(a, &[(Ns::Svg, "viewBox")])) {
            }
        }
        Kindof::Path => {
            if let Some(path) = pairs_non_empty(pairs_of(a, &[(Ns::Svg, "d"), (Ns::Svg, "viewBox")])).filter(|_| !src.geometry_carried) {
    if matches!(src.kind, Kindof::Object("caption" | "measure" | "scene_3d")) && !src.geometry_carried {
        let kept = intern_outline(r, shared, src.el.name.as_str(), &[], false)?;
        let number = |name: &str| sheet.cell(name).and_then(|c| c.value.as_ref()?.number());
        let flip = |name: &str| if number(name) == Some(1.0) { "1" } else { "0" };
        let angle = number("Angle").unwrap_or(0.0).to_string();
        let (width, height) = (number("Width").unwrap_or(0.0).to_string(), number("Height").unwrap_or(0.0).to_string());
        let pairs = vec![
            ("Angle", angle.as_str()),
            ("FlipX", flip("FlipX")),
            ("FlipY", flip("FlipY")),
            ("Width", width.as_str()),
            ("Height", height.as_str()),
        ];
    let plain = if src.geometry_carried {
        None
    } else {
        match src.kind {
            Kindof::Circle | Kindof::Ellipse => Some(pairs_of(a, &[(Ns::Draw, "kind"), (Ns::Draw, "start-angle"), (Ns::Draw, "end-angle")])),
            Kindof::RegularPolygon => Some(pairs_of(a, &[(Ns::Draw, "corners"), (Ns::Draw, "concave"), (Ns::Draw, "sharpness")])),
            Kindof::Rect | Kindof::Polyline | Kindof::Polygon | Kindof::Path => Some(Vec::new()),
            Kindof::Frame if src.frame_text => Some(Vec::new()),
            _ => None,
        }
    };
    match plain {
        Some(outline) => {
            let kept = intern_outline(r, shared, src.el.name.as_str(), &outline, src.bare_text)?;
        }
        None if !matches!(src.kind, Kindof::Group | Kindof::Object(_) | Kindof::Kept(_)) => {
            let kept = intern_outline(r, shared, src.el.name.as_str(), &[], src.bare_text)?;
