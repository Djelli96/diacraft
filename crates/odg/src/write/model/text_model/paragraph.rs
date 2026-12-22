        let style = self.paragraph_style_name(cx);
        self.texts.own_faces.clear();
        let style = style?;
        let (open, close) = match cx.held.and_then(|h| h.para.element.as_ref()) {
            Some(shell) => {
                match self.shell_tags(shell, attr, cx.page, pfx)? {
                    Some(tags) => (tags.open, tags.close),
                    None => self.plain_paragraph_tags(style.as_deref(), pfx)?,
                }
            }
            None => self.plain_paragraph_tags(style.as_deref(), pfx)?,
        };
        self.work.charge_steps(held_runs.len())?;
        let field_ranges: HashSet<(usize, usize)> = cx
            .para
            .inlines
            .iter()
            .filter_map(|i| if let Inline::Field { at, len, .. } = i { Some((*at, at.saturating_add(*len))) } else { None })
            .collect();
        for run in held_runs {
            let range = (run.from as usize, run.to as usize);
            if run.style.stamp.is_some() {
                // A `text:span`: written for the model's own run that is its place.
                continue;
            }
            let Some(shell) = run.element.as_ref() else { continue };
                continue;
            }
            if range.0 > range.1 || range.1 > cx.para.count {
                continue;
            }
            let Some(tags) = self.shell_tags(shell, None, cx.page, pfx)? else { continue };
            // The check of the bytes made reads the elements it maps (spans, the fields of the standard's list, marks); any other makes the paragraph one it does not read.
            if !raw {
        let mut stretches: Vec<(usize, usize, u32)> = Vec::new();
        for s in &cx.para.stretches {
            match stretches.last_mut() {
                _ => stretches.push((s.start, s.end, s.row)),
            }
        }
        // **The runs the file had inside a stretch of one row are written as they were**: the model holds three runs of one style as one stretch of one row, and one span
        // over it was no span of the file's, so the row was "not confirmed" and the text rode in DiaCraft's data whole (a paragraph the reader then read back with the markup's runs
        // forgotten: the hyperlinks among them, and a check that found one run where it had three).
        // The row the paragraph's own text is on, when the file's paragraph says it (the text properties of its style): its stamp is the whole row's.
        let own_stamp =
            cx.held.filter(|h| h.row_holds).and_then(|h| h.para.style.held.iter().find(|v| !v.group.is_paragraph())).and_then(|v| v.stamp);
        // The stretches that are the file's own spans, whatever came of them: no span is made for them again.
        let mut cursor = SlotCursor::new(&cx.para.chars);
        for &(start, end, row) in &stretches {
            facts.used_char.insert(row);
            // Only a row that holds a language is written into a triplet: the letters of the others are not counted.
            let slot = if char_rows.row(row).is_some_and(|r| r.cells.contains_key("LangID")) {
                let walked = cursor.walked();
                let slot = cursor.slot(start, end);
                self.work.charge_steps(cursor.walked().saturating_sub(walked) / 64)?;
                slot
            } else {
                FontSlot::Latin
            };
            let Some((props, lossy)) = char_rows.props_in(row, slot) else { continue };
            facts.native &= !lossy;
            if !props.writes() {
                continue;
            }
            // A row no held span says is not confirmed: the file would number it again, and give it the cells of its chain.
            }
            // Text of no span of the file's that is on the row the paragraph's style gives its own text needs no span: the paragraph's style says it.
            if held_run.is_none() && own_stamp == Some(row_stamp) {
                continue;
            }
            if !confirmed {
                facts.native = false;
            }
            let Some(name) = self.run_style_name(&props, char_rows.row(row), held_run, confirmed)? else { continue };
            let tags = self.span_tags(&name, held_run.filter(|_| confirmed), cx, pfx)?;
        for inline in &cx.para.inlines {
            match inline {
                Inline::Field { at, len, ix, bytes } => {
                    let shown = cx.para.chars.get(bytes.0..bytes.1).unwrap_or_default();
                        Some(FieldKind { local, whole }) => {
                            facts.used_field.insert(*ix);
                            // The element is written whatever the row says; a row that says more than it reads back as is carried.
                            facts.native &= whole;
                            // `NOW()` is the date or the time the file's element was (the reader maps both to it).
                            let now = matches!(local, "date" | "time");
                                .get(&(*at, at.saturating_add(*len)))
                                .and_then(|r| r.element.as_deref())
                        }
                        None => {
                            // A field no element of the file stands for: its shown text, said.
                            facts.as_text = facts.as_text.saturating_add(1);
                            facts.native = false;
                        }
                    }
                }
                Inline::Mark { at, node } => match node {
                    RawNode::Element(el) => match self.kept_element(el, cx.page, pfx)? {
                        None => {
                            // A mark whose prefix the page binds nothing for is not written, and the save says so.
                            self.texts.unbound = self.texts.unbound.saturating_add(1);
                            facts.native = false;
                        }
                    },
                    _ => facts.native = false,
                },
            }
        }
