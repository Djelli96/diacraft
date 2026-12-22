    let name = CellName::new(name);
    match m.cells.get(&name) {
        Some(c) if ok => {
            p.cells.insert(name, c.clone());
        }
        // The reader rebuilds the cell and the model's is not what it gives: the reader's form is another cell, so that the model's is written.
        _ => {
            let label = name.as_str().to_owned();
            p.cells.insert(name, unlike(&label));
        }
    }
    match n.frame {
        Frame::TwoD { cx, cy, w, h, angle, flip } => {
            let pin = |name: &str| m.cells.get(name);
            // A place that is half the size is what the reader gives, unless the model's size is not the one the markup says (a 3-D scene turned, written in the box LibreOffice fits it into): the
            // cached half of the box is then not the model's.
            // The pin is what the reader gives: the markup's edge plus the place the shape carries, by the map of the turn and the mirrors the markup has, when the
            // reader derives it (`tier3::derive_pins`, `tier3::derive_turned`), and the centre otherwise; a pin that is what the reader gives is not carried.
            let (px, py) = expected_pin(m, (cx, cy), (w, h), angle, flip);
            // `Angle`, `FlipX` and `FlipY` are written only when they are not 0: the constant 0 is the default the reader gives a cell
            // it leaves out. A shape the writer wrote turned (`draw:transform`) or mirrored has the cell the reader gives it: the turn, and 1. A cell that
            // is not the number written is the model's alone (a turn of more than a half turn is written as the turn it is, the other way round).
            let written = [("Angle", angle), ("FlipX", f64::from(u8::from(flip.0))), ("FlipY", f64::from(u8::from(flip.1)))];
            for (name, value) in written {
                if value != 0.0 {
                    continue;
                }
                // Nothing written: a cell that is the constant 0 is the default the reader gives. Any other cell is not in the rebuild, so it is the model's alone and
                // is carried (the reader would have none), and so is a 0 that has to come back as a cell (`zero_rides`).
                if let Some(c) = m.cells.get(name)
                    && constant_near(Some(c), 0.0)
                    && !zero_rides(shape, c)
                {
                    p.cells.insert(CellName::new(name), c.clone());
                }
            }
        }
        Frame::OneD => {
            let pin = |name: &str| m.cells.get(name);
            let end = |name: &str, glued: bool| glued || plain_number(pin(name));
            // The local pin is the reader's only with the value the reader gives it too, half the length and 0: a shape whose own `Width` or `Height` is another (a figure with a frame of its
            // own) holds another value under the same formula, which is carried.
            let at = |name: &str| pin(name).and_then(|c| c.value.as_ref()?.number());
            let length = at("BeginX").zip(at("BeginY")).zip(at("EndX").zip(at("EndY"))).map(|((bx, by), (ex, ey))| (ex - bx).hypot(ey - by));
            let holds = |name: &str, want: f64| at(name).is_some_and(|v| to_nine_places(v, want));
        }
        Frame::Segment => {
            // Every frame cell of the model is carried, and none is the reader's: a cell the reader makes of the polyline's box and the model lacks is said gone, and a cell the reader does not
            // make and the model lacks is nothing to say.
                if SEGMENT_MADE.contains(&name) || m.cells.contains_key(name) {
                    p.cells.insert(CellName::new(name), unlike(name));
                }
            }
        }
    }
    for name in n.style {
        if let Some(c) = m.cells.get(*name) {
            let read = if matches!(c.formula, FormulaSlot::Local(_)) {
                Cell { value: c.value.clone(), unit: c.unit.clone(), ..Cell::default() }
            } else {
                c.clone()
            };
            p.cells.insert(CellName::new(name), read);
        }
    }
    }
    if n.connector {
        // The route kind and the triggers of a glued end are the reader's, from the file's own `draw:type` and `Connect` rows.
        for (name, glued) in [("BegTrigger", n.glued[0]), ("EndTrigger", n.glued[1])] {
            if glued && let Some(c) = m.cells.get(name) {
                p.cells.insert(CellName::new(name), c.clone());
            }
        }
    }
    if let Some(row) = n.layer {
        let reads = Cell::constant(diacraft_doc::Value::from_text(&row.to_string()));
        p.cells.insert(CellName::new("LayerMember"), reads);
    }
    if n.text_native {
        for s in m.sections.iter().filter(|s| matches!(s.name.as_str(), "Paragraph" | "Character" | "Field")) {
                p.sections.push(Arc::new(unlike_section(&SectionKey::new(s.name.as_str(), s.ix))));
            } else {
                p.sections.push(Arc::clone(s));
            }
        }
    }
    let connection_key = SectionKey::new("Connection", None);
    match m.sections.iter().find(|s| s.name.as_str() == "Connection") {
        Some(s) if n.connection && markup_says_all(s) => p.sections.push(Arc::clone(s)),
        _ => p.sections.push(Arc::new(unlike_section(&connection_key))),
    }
    let user_key = SectionKey::new("User", None);
    let model_user = m.sections.iter().find(|s| s.name.as_str() == "User");
        let name = if n.connector { "DiaCraftRoute" } else { "ODFObject" };
        model_user.map(|s| s.rows.iter().filter(|r| r.name.as_deref() == Some(name)).cloned().collect()).filter(|rows: &Vec<_>| !rows.is_empty())
    } else {
        Some(Vec::new())
    };
        .alt
        .into_iter()
        .flat_map(|(title, description)| [(diacraft_doc::alt_text::TITLE_ROW, title), (diacraft_doc::alt_text::DESCRIPTION_ROW, description)])
        .filter(|(_, text)| !text.is_empty())
        .map(|(name, text)| Arc::new(diacraft_doc::alt_text::standard_row(name, text)))
        .collect();
    match marker {
        Some(rows) if rows.is_empty() && alt_rows.is_empty() => {}
        Some(rows) => {
            let mut section = Section::new("User", None);
            section.rows = rows.into_iter().chain(alt_rows).collect();
            p.sections.push(Arc::new(section));
        }
        None => p.sections.push(Arc::new(unlike_section(&user_key))),
    }
