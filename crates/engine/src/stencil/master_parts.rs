    let cells = &mut sheet.cells;
    // The master's shape sits with its box at the origin of the master (our choice).
    put(cells, "PinX", length_formula("Width*0.5", w * 0.5));
    put(cells, "PinY", length_formula("Height*0.5", h * 0.5));
    // A scaled master's size in drawing units is its size on paper times the denominator of its scale (`scale.rs`): written with all its digits.
    let rescaled = scale::rescales(spec, units);
    let size_cell = |n: f64| if rescaled { meta::exact_length(n) } else { length(n) };
    put(cells, "Width", size_cell(w));
    put(cells, "Height", size_cell(h));
    // The formulas written on creation.
    put(cells, "LocPinX", length_formula("Width*0.5", w * 0.5));
    put(cells, "LocPinY", length_formula("Height*0.5", h * 0.5));
    // A line end is drawn pointing right with its pin on its tip.
    line_ends::pin_at_tip(spec, cells, w, h);
    for flat in ["Angle", "FlipX", "FlipY", "ResizeMode"] {
        put(cells, flat, plain(0.0));
    }
    // The text block is the shape, or the part of it the master names.
    let text = spec.text_box();
    let (centre_x, centre_y) = (text.x + text.w / 2.0, text.y + text.h / 2.0);
    put(cells, "TxtPinX", length_formula(&format!("Width*{}", number_text(centre_x)), centre_x * w));
    put(cells, "TxtPinY", length_formula(&format!("Height*{}", number_text(centre_y)), centre_y * h));
    put(cells, "TxtLocPinX", length_formula("TxtWidth*0.5", text.w * w * 0.5));
    put(cells, "TxtLocPinY", length_formula("TxtHeight*0.5", text.h * h * 0.5));
    put(cells, "TxtWidth", length_formula(&format!("Width*{}", number_text(text.w)), text.w * w));
    put(cells, "TxtHeight", length_formula(&format!("Height*{}", number_text(text.h)), text.h * h));
    put(cells, "TxtAngle", plain(0.0));
        for (name, value) in [("BeginX", 0.0), ("BeginY", 0.0), ("EndX", w), ("EndY", 0.0)] {
            put(cells, name, length(value));
        }
        // The line ends, the pattern and the route are the master's: an instance inherits them.
        for (name, cell) in look.cells() {
            put(cells, name, cell);
        }
        if spec.is_fixed_1d() {
            // Route style 16 (centre to centre) keeps its geometry: a glued end that moves is followed, and no route is laid over the figure.
            put(cells, "ShapeRouteStyle", plain(16.0));
        }
    }
    if !spec.is_connector() {
        put(cells, "ShapeSplit", plain(1.0));
    } else if !spec.is_fixed_1d() {
        put(cells, "ShapeSplittable", plain(1.0));
    }
        Outline::Group { members, .. } => (ShapeType::Group, ShapeList::from_vec(group_master::build_members(spec, members))),
        _ => (ShapeType::Shape, ShapeList::default()),
    // The inks, weights and ends of an Embellishments master, on the shape and each member: no table of outlines says them.
    #[cfg(feature = "stencil-tables")]
    // A size the scale changed is no whole number of the nine decimals the builder rounds to either: what a formula gives is worked out again.
    let resized = dressed || rescaled;
    // What the family changes of its masters, last, and held to the caps of a master (`family::Family::finish`).
    if let Some(finish) = catalogue::current().finisher_of(spec) {
    }
    // The one-dimensional masters whose size follows a rule of their own take their frame and figure from it (`own_frames.rs`).
    #[cfg(feature = "stencil-tables")]
    // A text a cell of the master holds says `STR` (the unit of a string): the master's cells are the ones an instance inherits, and a program that reads the `U`
    // takes a text with none for a number it cannot read. The tables say it where they make a cell, and this is what no table forgot.
    shape.fit_string_units();
    if resized || framed {
    }
    // After the values to work out again are forgotten: what a theme answers has none to work out in a build.
    #[cfg(feature = "stencil-tables")]
