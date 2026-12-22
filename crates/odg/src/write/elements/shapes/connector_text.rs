        let sheet = &*n.shape.sheet;
        if n.shape.name_u.as_deref().is_some_and(crate::write::splice::has_bad_char)
            || n.shape.name.as_deref().is_some_and(crate::write::splice::has_bad_char)
        {
            return refuse(crate::write::splice::WORDS_XML_CHAR);
        }
        let draw_type: Option<String> = match (kind("ShapeRouteStyle"), kind("ConLineRouteExt")) {
            (Some(2.0), Some(1.0)) => Some("line".to_owned()),
            (Some(1.0), Some(2.0)) => Some("curve".to_owned()),
            _ => None,
        };
        let (segs, hops) = if file_route.is_some() || no_path {
            (Vec::new(), false)
                            .ok_or(WriteError::Unsupported("a new connector whose route is not a path the writer writes"))?,
                        true,
                    ),
                },
            }
        };
        let (path, view_box) = if file_route.is_some() || no_path {
            (String::new(), String::new())
        } else {
            if new_style {
                ops.push(Op { prop: GRAPHIC, ns: Ns::Draw, local: "textarea-horizontal-align", val: Val::Text("center".to_owned()) });
            }
            } else {
                None
            };
            if (new_style || padding.is_some()) && sheet.cell("VerticalAlign").is_none() {
                ops.push(Op { prop: GRAPHIC, ns: Ns::Draw, local: "textarea-vertical-align", val: Val::Text("middle".to_owned()) });
                display.adds.push("VerticalAlign");
            }
            if let Some([left, right]) = padding {
                for (cell, local, value) in [("LeftMargin", "padding-left", left), ("RightMargin", "padding-right", right)] {
                    ops.retain(|op| (op.ns, op.local) != (Ns::Fo, local));
                    ops.push(Op { prop: GRAPHIC, ns: Ns::Fo, local, val: Val::Length(value) });
                    display.adds.push(cell);
                }
            }
        }
                .iter()
                .any(|c| c.from_cell.as_deref().is_some_and(|f| f.starts_with("Begin") == begin) && c.to_part != Some(3) && !onto(c.to_sheet))
        };
            outline_sections: 1,
            picture: false,
            connection: !sheet.sections.iter().any(|s| s.name.as_str() == "Connection") || standard_connection(sheet),
            connector: true,
            picture_bytes: None,
            expected: diacraft_doc::ShapeType::Shape,
        // **A connector another connector is glued to is named**: the end that names it was written with the id given it, and a connector written without one would leave that end
        // naming nothing, so that the file read back has it free (its glue lost, its ends values) where the drawing had it glued.
            if c.to_part.is_some_and(|p| p >= 100) && onto(c.to_sheet) {
                continue;
            }
            let target = id_of(c.to_sheet).ok_or(WriteError::Unsupported("a connector glued to a shape the writer cannot name"))?;
            match c.to_part {
                Some(3) => {}
                Some(p) if p >= 100 => {
                    let attr = format!("{label}-glue-point");
                    let id = glue_of(c.to_sheet, p - 100)
                        .ok_or(WriteError::Unsupported("a connector glued to a connection point past the ones a shape can hold"))?;
                }
                _ => return refuse("a connection of a kind the writer does not know"),
            }
        }
