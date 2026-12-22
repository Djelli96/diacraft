        // A drawn line is no connector, glued or not: with route cells an arc or a curve would be a connector whose path the writer does not write, and the file read again
        // would route it.
        }
        // The frame of a segment is worked out from its ends by the formulas the reader gives it: the copy holds them so, when what the shape resolves to is what
        // they give, and the writer finds the frame what the file gives back and carries nothing of it in DiaCraft's extension.
        let frame = [
            ("PinX", "(BeginX+EndX)/2", (bx + ex) / 2.0),
            ("PinY", "(BeginY+EndY)/2", (by + ey) / 2.0),
            ("Width", "SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)", (ex - bx).hypot(ey - by)),
            ("Angle", "ATAN2(EndY-BeginY,EndX-BeginX)", (ey - by).atan2(ex - bx)),
        ];
        for (name, formula, value) in frame {
                && held.value.as_ref().and_then(Value::number).is_some_and(|n| (n - value).abs() <= 1e-9 * (1.0 + value.abs()))
                && let Some(text) = held.value.as_ref().map(Value::text)
            {
            }
        }
        // The reader gives a segment its pin at half its height. A drawn arc holds it where its chord lies, as another share of the height (`Height*0`, `Height*1`): the copy
        // holds that formula too, so that the writer carries it and the arc reads back with it. Only a drawn line has it so: a shape of no master that is no connector of a route.
        if !marked
            && !routed
            && shape.master.is_none()
            && shape.master_shape.is_none()
            && let Some(FormulaSlot::Local(own)) = shape.sheet.cells.get("LocPinY").map(|c| &c.formula)
            && let Some(share) = own.source.strip_prefix("Height*").and_then(|k| k.parse::<f64>().ok()).filter(|k| k.is_finite())
        {
                && let Some(value) = held.value.as_ref()
                && value.number().is_some_and(|n| (n - share * height).abs() <= 1e-9 * (1.0 + height.abs()))
            {
        // The frame a member has from its master stays the master's formulas, a member of groups that keep their frame by a face too: a classifier's parts follow their group by
        // formulas of the master, which the file would otherwise hold as values.
            style = Some(found);
            let (kind, appearance) = match found {
                PathStyle::RightAngle => (1.0, 1.0),
                PathStyle::Straight => (2.0, 1.0),
                PathStyle::Curved => (1.0, 2.0),
                PathStyle::CentreToCentre => (16.0, 1.0),
            };
            // A route cell the shape holds already (a copy of a connector of the file) is kept as the shape resolves it.
            let held = |name: &str, otherwise: f64, work: &mut Work| -> Result<Cell, String> {
                Ok(self
                    .filter(|_| shape.sheet.cell(name).is_some())
                    .unwrap_or_else(|| Cell::constant(Value::from_text(&number_text(otherwise)))))
            };
            let (kind, appearance) = if routed {
                (held("ShapeRouteStyle", kind, work)?, held("ConLineRouteExt", appearance, work)?)
            } else {
                (Cell::constant(Value::from_text(&number_text(kind))), Cell::constant(Value::from_text(&number_text(appearance))))
            };
            sheet.cells.insert(CellName::new("ShapeRouteStyle"), kind);
            sheet.cells.insert(CellName::new("ConLineRouteExt"), appearance);
        }
        // **What the shape holds of its own that is carried as it is** (the marker of a route that is the engine's to make again, `User` rows, the layer, rounded corners, a moved text
        // block, any other cell or section) and what a style gives it that has no attribute of a file (rounded corners and a shadow).
        // The text, whole: its characters, the markers of its runs, paragraphs and tabs, and its fields (the writer carries what a text holds beyond its characters in DiaCraft's
        // own data on the shape's style). Only the formatting a style sheet gives it is lost, and said. **What the shape shows through its master is the shape's own in the file**:
        // another program has no master to ask.
        // The line look a connector takes from its master stays the master's.
        if one_d {
        // the sections merged with the master's and the cells its master gives the text, so each node is moved to stand after the cell or the section it followed.
        sheet.take_places_of(&shape.sheet);
        // A link to the `Theme` style the copy does not carry (the three links are not that one style: a master that links a style of its own for a family) is dropped:
        // said, as every other thing a new shape has that the file does not hold is.
        if carried.is_none()
            && self.theme.is_some_and(|t| [shape.sheet.links.line, shape.sheet.links.fill, shape.sheet.links.text].contains(&Some(t)))
        {
    if let Some(cell) = cell {
        sheet.cells.insert(CellName::new(name), cell);
    }
    let copy = Shape {
        id: shape.id,
        name: shape.name.clone(),
        name_u: shape.name_u.clone(),
        kind: shape.kind.clone(),
        master: shape.master,
        master_shape: shape.master_shape,
        del: false,
        sheet: Arc::new(sheet),
        text,
        data1: shape.data1.clone(),
        data2: shape.data2.clone(),
        data3: shape.data3.clone(),
        foreign,
        // None, or the markers of a shape whose members are all deleted, which the writer keeps in the shape's data.
        children: shape.children.clone(),
        raw: without_ids(&shape.raw),
        passthrough: owner_nodes,
