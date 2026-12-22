        // The frame's and the pose's formulas come back: their entry of DiaCraft's document file carries them, checked against the frame the reader rebuilds.
        let formulas = up && self.frame_reads_back(at, work)?;
        for name in FRAME_IF_SET {
        // What else the group's own sheet holds (a cell of its own, a section) is the group's data: kept as it is, for the writer to carry or refuse.
        for (name, cell) in shape.sheet.cells.iter() {
            work.tick(1)?;
            if !FRAME.contains(&name.as_str()) && !FRAME_IF_SET.contains(&name.as_str()) {
                sheet.cells.insert(name.clone(), cell.clone());
            }
        }
        for section in &shape.sheet.sections {
            work.tick(1)?;
            sheet.sections.push(Arc::clone(section));
        }
        sheet.raw = without_ids(&shape.sheet.raw);
        if formulas {
            // The group's own formulas of its frame, then the ones its master gives it, naming the shapes of the instance (as a member's, below).
        // nodes are moved to stand after the cell or the section they followed.
        sheet.take_places_of(&shape.sheet);
        let (mut members, mut lost): (Vec<Arc<Shape>>, Lost) = (Vec::new(), 0);
        members.try_reserve_exact(shape.children.len()).map_err(|_| "there is not enough memory to save the new shapes".to_owned())?;
        for (place, member) in shape.children.iter().enumerate() {
            work.tick(1)?;
            if member.del {
                members.push(Arc::clone(member));
                continue;
            }
            let member_at = at.child(u32::try_from(place).map_err(|_| "a group has too many members".to_owned())?);
            // A member the file does not hold is as new as a shape of the page's top level that it does not hold: an object among them (a copy of a group that holds one)
            // moves into it: it is left as it is, like a shape of the file at the top of the page, unless an earlier save flattened it.
            if !self.page_held.holds(member) && is_object(member, work)? {
                return Err(OBJECT_NOT_IN_FILE.to_owned());
            }
            let entry = if matches!(self.page_held, PageBasis::Model) && self.page_held.holds(member) {
                let kept = constants(member, self.page_held, at.path.len().saturating_add(1), work)?.unwrap_or_else(|| Arc::clone(member));
                let kept = self.restated(&kept, &member_at, work)?.unwrap_or(kept);
                Entry { flat: kept, lost: 0, style: None }
            } else if self.page_held.holds(member) && !self.was_flattened(member.id) {
                let (copy, lost) = self.held_at(member, &member_at, work)?;
                Entry { flat: copy.unwrap_or_else(|| Arc::clone(member)), lost, style: None }
            } else {
                let entry = self.shape_at(member, member_at, formulas, work)?;
                self.note(member.id, entry.lost);
                entry
            };
            lost |= entry.lost;
            members.push(entry.flat);
        }
        // A new group is named after its `ID` when it has no name unique among the page's groups: the key its entry in DiaCraft's document file is found by.
        let given = self.group_names.get(&shape.id);
        let copy = Shape {
            id: shape.id,
            name: given.map_or_else(|| shape.name.clone(), |n| Some(Arc::clone(n))),
            name_u: given.map_or_else(|| shape.name_u.clone(), |n| Some(Arc::clone(n))),
            kind: shape.kind.clone(),
            master: shape.master,
            master_shape: shape.master_shape,
            del: false,
            sheet: Arc::new(sheet),
            // A group's own text is carried as it is: the writer writes it in the group's face, one more member of the group, from the words
            text: shape.text.clone(),
            data1: shape.data1.clone(),
            data2: shape.data2.clone(),
            data3: shape.data3.clone(),
            foreign: shape.foreign.clone(),
            children: ShapeList::from_vec(members),
            raw: without_ids(&shape.raw),
            passthrough: owner_nodes,
            // The slot goes with the copy, as `raw` and `passthrough` do, but for the ids of the file's own.
            ext: ext_without_ids(&shape.ext),
        };
