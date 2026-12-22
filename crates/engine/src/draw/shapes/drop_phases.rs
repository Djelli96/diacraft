    let units = stencil::Units::of_page(doc, page);
    let master = stencil::ensure_master_in(doc, spec, units)?;
    let (length, height) = spec.size_in(units);
    let usable = |(hx, hy): &(f64, f64)| {
        let ends = [("begin x", x - hx), ("end x", x + hx), ("begin y", y - hy), ("end y", y + hy)];
        ends.iter().all(|(name, at)| checked(name, *at).is_ok())
    };
    let scaled = scaling.scale(unscaled.0).zip(scaling.scale(unscaled.1)).filter(|half| !scaling.beyond() || usable(half));
    let (scaling, half) = match scaled {
        Some(half) => (scaling, half),
        None => (scaling.too_big(), unscaled),
    };
    };
    let at = require_shape(doc, page, info.id)?;
    let master_says_no_fill =
        shape.text = Some(Arc::new(text));
    } else if own_text.is_some() {
        shape.text = own_text;
    }
    let mut counted = shape.counted_sheet();
    if matches!(routed_row, Some(Frame::Run | Frame::Level(_) | Frame::Rise(_))) {
        for cell in LINK_FRAME {
        }
    }
    let own_length = match routed_row {
        Some(Frame::Thick(mm)) => Some(("Height", by_ratio(mm).unwrap_or(mm / 25.4))),
        Some(Frame::Rise(mm)) => Some(("Width", by_ratio(mm).unwrap_or(mm / 25.4))),
        Some(Frame::Level(mm)) => by_ratio(mm).map(|inches| ("Height", inches)),
        _ => None,
    };
    if let Some((name, inches)) = own_length {
        counted.set_cell(&held, drop_scale::exact_length(inches)).map_err(|e| Problem::failed(e.to_string()))?;
    }
        // No route marker, and no route section: the geometry is the master's. And no routable flag or dynamic glue: a figure no one routes is no connector to the VSDX
        // application either, which would lay a route over its geometry.
        counted.remove_sections(|section| matches!(section.name.as_str(), "User" | "Geometry"));
                Some(scaled) => {
                    counted.set_cell(&held, drop_scale::exact_length(scaled)).map_err(|e| Problem::failed(e.to_string()))?;
                }
                None => {
                    counted.remove_cell(&held);
                }
            }
        }
            }
            if let Some(Frame::Raised(mm)) = row
                && let Some(inches) = by_ratio(mm)
            {
                counted.set_cell(&height_cell, drop_scale::exact_length(inches)).map_err(|e| Problem::failed(e.to_string()))?;
            }
        }
        // A master whose one shape is a group gives the line its members, whose formulas follow the line's (GEN-1D-2); a page with no room for them takes nothing.
        name: name.to_string(),
        // A line's width is the distance between its ends.
