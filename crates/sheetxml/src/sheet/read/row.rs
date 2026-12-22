        // The row, and every string it keeps: its names, its type where it is new, and the attributes that go to `raw` (a number or a flag that reads as it is
        // written is typed).
        let mut bytes = ROW_BYTES;
        let mut kept = 0usize;
        for (k, v) in &el.attrs {
            let more = match k.as_str() {
                "N" if !v.is_empty() => price::arc_str(v.len()),
                "LocalName" => price::arc_str(v.len()),
                "T" => self.intern_bytes(v),
                "IX" if canonical_u32(v).is_some() => 0,
                "Del" if v == "1" => 0,
                _ => {
                    kept += 1;
                    price::raw_attr_bytes(kept - 1, k.len(), v.len())
                }
            };
            bytes = bytes.saturating_add(more);
        }
        self.take_bytes(bytes)?;
        for (k, v) in &el.attrs {
            match k.as_str() {
                "N" => {
                    if v.len() > MAX_NAME_BYTES {
                        return Err(LimitError { kind: LimitKind::NameBytes, max: MAX_NAME_BYTES as u64 });
                    }
                    if v.is_empty() {
                        row.raw.push(k, v);
                    } else {
                        row.name = Some(Arc::from(v.as_str()));
                    }
                }
                "LocalName" => row.local_name = Some(Arc::from(v.as_str())),
                "T" => row.row_type = Some(self.intern(v)),
                "IX" => {
                    let (ix, needs_raw) = read_u32(v);
                    row.ix = ix;
                    if needs_raw {
                        row.raw.push(k, v);
                    }
                }
                "Del" => {
                    let (del, needs_raw) = read_flag(v);
                    row.del = del;
                    if needs_raw {
                        row.raw.push(k, v);
                    }
                }
                _ => row.raw.push(k, v),
            }
        }
        let mut order = std::mem::take(&mut self.row_order);
        order.clear();
        let mut typed = 0usize;
        for node in &el.children {
            let Node::El(child) = node else {
                self.pass_other(&mut row.passthrough, typed, node)?;
                continue;
            };
            let csc = sc.enter(child);
            if csc.is_ours(child) && child.is("Cell") {
                let (cells, passthrough) = (&mut row.cells, &mut row.passthrough);
                if self.put_cell(cx, cells, &mut order, passthrough, typed, child)? {
                    typed += 1;
                }
            } else {
                self.pass_element(&mut row.passthrough, typed, child)?;
            }
        }
        self.seal_order(&mut row.cells, &order)?;
        self.row_order = order;
        self.max_cells_in_one_place = self.max_cells_in_one_place.max(row.cells.len());
    let wants_ix = match keying {
        Keying::Indexed => true,
        Keying::Either => row.name.is_none(),
        Keying::Named => false,
    };
