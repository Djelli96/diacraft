    }
    // An extrusion is read as the ordinary custom shape it is on: its attributes stay with the geometry as held, and are counted as what the model has no slot for.
        r.keep("extrusion");
    }
    let ty = attrs.peek(Ns::Draw, "type").unwrap_or("non-primitive");
        Some(Some(Ok(vb))) => vb,
        Some(Some(Err(_))) => {
            r.warn("view_box_empty", || "a custom shape's view box has a width or height of 0; it is drawn as its frame".to_owned());
        }
        _ => {
            r.warn("view_box_unreadable", || "a custom shape's view box is missing or cannot be read; 0 0 21600 21600 is used".to_owned());
            ViewBox { left: 0.0, top: 0.0, width: 21600.0, height: 21600.0 }
        }
    };
    let mut equations_in = Vec::new();
    for child in eg.elements() {
        let mark = names.enter(child);
        if names.is(child, Ns::Draw, "equation") {
            equations_in.push(child);
            if equations_in.len() > equations::MOST_EQUATIONS {
                names.leave(mark);
                return Err(OdgError::TooComplex { what: "equations in one shape", max: equations::MOST_EQUATIONS as u64 });
            }
        }
        names.leave(mark);
    }
            Ok(parts) => out.sections = sections_of(r, parts)?,
            Err(PathFault::Error(e)) => return Err(e),
            Err(PathFault::Malformed) => {
                r.warn("geometry_unreadable", || "a custom shape's path breaks the syntax; it is drawn as its frame".to_owned());
                out.as_box = true;
            }
        },
        None => {
            // A type and no path. An `ooxml-` name the preset gallery holds is drawn from the preset, evaluated at the frame's size
            // with the modifiers as its adjust values and read as values; any other type is the frame's box and counted. The element is
            // kept either way.
            match preset_name(ty).map(|name| preset_sections(r, name, space, &ctx.mods)).transpose()? {
                Some(Some(parts)) => {
                    r.keep("shape_type_preset");
                    out.sections = sections_of(r, parts)?;
                }
                _ => {
                    out.as_box = true;
                    r.keep("shape_type");
                    // A `rectangle` is its frame's box exactly: counted, as R31 says, and not said to a person as a stand-in (`unknown_shape_type`).
                    if ty != "rectangle" {
                        r.report.boxed_shapes = r.report.boxed_shapes.saturating_add(1);
                    }
                }
            }
        }
    }
