        if depth > self.caps.shape_depth {
            return Err(VsdxError::Limit { kind: LimitKind::ShapeDepth, max: self.caps.shape_depth as u64 });
        }
        if ps.shapes >= self.caps.shapes_per_part {
            return Err(VsdxError::Limit { kind: LimitKind::ShapesInAPart, max: self.caps.shapes_per_part as u64 });
        }
        if self.shapes_left == 0 {
            return Err(VsdxError::Limit { kind: LimitKind::Shapes, max: self.caps.shapes as u64 });
        }
        self.take_items(1 + el.attrs.len())?;
        let bytes = cost::attrs_bytes(cost::shape_bytes(before), &el.attrs, cost::shape_attr(ps.is_master));
        self.take_bytes(bytes)?;
        ps.shapes += 1;
        self.shapes_left -= 1;
        self.max_shape_depth = self.max_shape_depth.max(depth);
        let mut has_id = false;
        let mut id_is_a_number = false;
        for (k, v) in &el.attrs {
            match k.as_str() {
                "ID" => {
                    has_id = true;
                    let (id, needs_raw) = read_u32(v);
                    id_is_a_number = id.is_some();
                    shape.id = id.unwrap_or(0);
                    if needs_raw {
                        shape.raw.push(k, v);
                        self.notes.warn("shape_id_not_a_number", || {
                            format!("a shape in {} has an ID that is not a plain unsigned number", ps.name.escape_debug())
                        });
                    }
                }
                "Name" => shape.name = Some(Arc::from(v.as_str())),
                "NameU" => shape.name_u = Some(Arc::from(v.as_str())),
                "Type" => shape.kind = ShapeType::read(Some(v)),
                "Master" if !ps.is_master => {
                    let (master, needs_raw) = read_u32(v);
                    shape.master = master;
                    if needs_raw {
                        shape.raw.push(k, v);
                    }
                }
                "MasterShape" if !ps.is_master => {
                    let (master_shape, needs_raw) = read_u32(v);
                    shape.master_shape = master_shape;
                    if needs_raw {
                        shape.raw.push(k, v);
                    }
                }
                "Del" => {
                    let (del, needs_raw) = read_flag(v);
                    shape.del = del;
                    if needs_raw {
                        shape.raw.push(k, v);
                    }
                }
                _ => {
        let own_master = shape.master.and_then(|id| self.master_index.get(&id).copied());
        let scope_for_members = if shape.master.is_some() { own_master } else { master_scope };
        let mut typed = 0usize;
        let mut tally = SheetTally::default();
        let mut text_seen = false;
        let mut foreign_seen = false;
        let mut shapes_seen = false;
        for node in &el.children {
            order.note(shape.passthrough.len(), sheet.passthrough.len());
            let Node::El(child) = node else {
                self.pass_other(&mut shape.passthrough, typed, node)?;
                continue;
            };
            let csc = sc.enter(child);
            if !csc.ns_of(child).is_ours() {
                self.pass_element(&mut shape.passthrough, typed, child)?;
                continue;
            }
            }
            let typed_here = match child.local() {
                "Text" if !text_seen => {
                    text_seen = true;
                // `ForeignData` is read only when `Type` is `Foreign`; on any other shape it is an unknown element (kept, no picture loaded).
                "ForeignData" if !foreign_seen && shape.kind == ShapeType::Foreign => {
                    foreign_seen = true;
                    true
                }
                _ => false,
            };
            if typed_here {
                typed += 1;
            } else {
                self.pass_element(&mut shape.passthrough, typed, child)?;
            }
        }
        let slot = match child.local() {
            "Data1" => &mut shape.data1,
            "Data2" => &mut shape.data2,
            _ => &mut shape.data3,
        };
            Some(text) if slot.is_none() => {
                self.take_bytes(arc_str(text.len()))?;
                *slot = Some(Arc::from(text));
        shape.children = members;
        self.put_rest(&mut shape.ext, "Shapes", rest)?;
