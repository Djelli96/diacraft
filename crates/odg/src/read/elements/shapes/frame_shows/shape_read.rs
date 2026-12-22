    let shows = match kind {
        Kindof::Kept(word) => {
            r.keep(word);
            return Ok(None);
        }
        _ => None,
    };
    // An object DiaCraft does not draw is a `Foreign` shape on its frame, counted by kind.
        (Kindof::Object(word), _) => Some(word),
        (Kindof::Frame, Some(FrameShows::Object)) => Some("frame_object"),
        _ => None,
    };
    // What a frame's object is called, for the placeholder it gets when it has no picture: found here, before any child's namespaces are in scope.
    count_object(r, kind, object);
    r.take_shape()?;
    let mut attrs = names.attrs(el);
    r.saw_attrs(attrs.len());
    let mut shape = Shape::new(id);
    shape.kind = ShapeType::Shape;
    // The element's own markup that no field reads is the `.odg`'s, and goes in the shape's `odf` slot at the end, never in the VSDX `raw` and `passthrough`.
    // The automatic style the shape named, as written (the shape's own slot holds the name).
    let style_name = held::named(r, cx.shared, &attrs, Ns::Draw, "style-name")?;
    if let Some(name) = attrs.take(Ns::Draw, "name") {
        r.take_bytes(name.len().saturating_mul(2))?;
        shape.name = Some(Arc::from(name));
        shape.name_u = Some(Arc::from(name));
    }
    let z = attrs.take(Ns::Draw, "z-index").and_then(units::integer);
    // Styles.
    let graphic = attrs.take(Ns::Draw, "style-name").and_then(|n| cx.set.find(r, Family::Graphic, n, cx.file));
    let paragraph = attrs.peek(Ns::Draw, "text-style-name").and_then(|n| cx.set.find(r, Family::Paragraph, n, cx.file));
    let mut sheet = Sheet { links: style.links, ..Sheet::default() };
    // Layer.
    if let Some(layer) = attrs.peek(Ns::Draw, "layer")
        && let Some(at) = {
            r.report.work.name_lookups = r.report.work.name_lookups.saturating_add(1);
            pcx.layers.get(layer).copied()
        }
    {
        attrs.take(Ns::Draw, "layer");
        put(r, &mut sheet, "LayerMember", cells::text(&at.to_string()))?;
    }
                Some(t)
            }
            None => {
                r.warn("transform_unreadable", || "a shape's draw:transform cannot be read; the shape reads as if it had none".to_owned());
                None
            }
        },
    };
            return Err(OdgError::TooComplex { what: "groups nested", max: MOST_GROUP_DEPTH as u64 });
        }
        // The frame of the group on the page: turned or flipped, or the box of its members, which the frame DiaCraft's document file keeps or the group's own
        // face may replace.
    let mut extra_glue: Vec<Arc<Row>> = Vec::new();
    let mut standard_glue = true;
    let mut has_connector_path = false;
            extra_glue = made.glue;
            standard_glue = made.standard_glue;
            // An object the reader does not draw (a fontwork) keeps its text as the file has it.
            text_turn = made.object.is_none().then_some(made.text_turn);
        }
        Kindof::Connector => {
                if let Some(glue) = glue {
                    // A `Connect` row: its fields and the two names it holds.
                    r.take_items(CONNECT_ITEMS)?;
                }
            }
        }
        Kindof::Frame | Kindof::Group | Kindof::Object(_) | Kindof::Kept(_) => {}
    }
    // Text, pictures, and the children kept.
    // A frame's text box or picture is read within its own namespace declarations.
    let mut shown_image = None;
    // What each paragraph of the shape's text named; the text's `.odg` data is made at the end, from the rows as they are then.
    let mut text_paragraphs: Vec<text::ParaOdf> = Vec::new();
    let mut bare_text = false;
            (None, mark)
        }
        // An object frame shows its replacement image, the first `draw:image` it holds, when it has one.
        Some(FrameShows::Object) => {
    // The default is for a connector whose style carries no data of DiaCraft's (a drawing of another program, or a shape DiaCraft gave none): where it carries some, the data is the
    // shape as DiaCraft had it, a text that turns with its line included (a one-dimensional master with no `TxtAngle`), and the overlay below gives it. A save of a connector the
    // default turned carries its `TxtAngle`, so the label stays level once the style holds data.
        (Kindof::Group, _) => Keep::Members,
        _ => Keep::NotText,
    };
    // The title and the description are rows of the `User` section, and the elements that became rows are not kept.
    // Tier 2: what the shape's own automatic style carries over what its native markup gave. A copy is read without it
    // A group's own style carries none.
    // The markers the `vsdx` shell of a shape written as one element holds.
    let mut own_markers: Vec<Arc<Shape>> = Vec::new();
    let (mut stale, mut stale_link, mut natives) = (Vec::new(), None, None);
    let mut carried = turned::Carried::default();
    // The outline DiaCraft's data carried: the cells' outline is then not the element's, and no value of the element's outline is held beside them.
    let mut geometry_carried = false;
    // Whether DiaCraft's data carried the rows of a gradient: the cells are then the model's own, and no value of a gradient of DiaCraft's own is held beside them.
    let mut gradient_carried = false;
    // What a custom shape's markup says of an extrusion, and what is to be read of it.
    let mut extruded = None;
            // Tier 3: an item whose native outputs changed since DiaCraft wrote it (LibreOffice edited the path, the text, the name or a line end) is left out, and what
            // the markup says stands.
            stale_sizes(r, resized, &mut stale)?;
            // The same for what the data says of the extrusion, which is judged part by part.
            geometry_carried = carries_geometry(&tier2);
            gradient_carried = tier2.sections.iter().any(|s| s.name.as_str() == "FillGradient");
            carried = turned::Carried::of(&tier2, geometry_carried);
            // The glue DiaCraft's data carries: a `Connect` row of the page for each end the markup cannot glue, kept for the page to take once it is numbered.
            let mut carried_glue = std::mem::take(&mut tier2.connects);
            }
            for end in carried_glue {
                r.take_items(CONNECT_ITEMS)?;
    // The `.odg` data of the shape: what no field reads, the style it named, the values its styles and its element hold beside their stand-in cells, with the stamps of the cells as
    // read (after tier 2), the units no cell spells and the paragraphs of its text.
    let facts = held::Facts {
