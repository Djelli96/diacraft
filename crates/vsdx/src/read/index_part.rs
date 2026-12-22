        self.rebuild(&part)?;
        let rels = RelMap::new(self.rels_of(&part)?);
        self.hold_rows(&part, rels.rows(), &derived.ids)?;
        self.finish_derived(derived);
        drop(sc);
        drop(root);
        self.give_bytes(held);
        Ok(())
        let mut unique_ids: HashSet<String> = HashSet::new();
        let mut masters: Vec<Arc<Master>> = Vec::new();
        for node in &root.children {
            let Node::El(child) = node else {
                self.pass_other(&mut kept.kept, masters.len(), node)?;
                continue;
            };
            let csc = sc.enter(child);
            // A child that is no master (another element, a `MasterShortcut`, whose `ShortcutURL` is never fetched) is held in place.
            if !csc.ns_of(child).is_ours() || !child.is("Master") {
                self.pass_element(&mut kept.kept, masters.len(), child)?;
                continue;
            }
            if masters.len() >= self.caps.masters {
                return Err(VsdxError::Limit { kind: LimitKind::Masters, max: self.caps.masters as u64 });
            }
                self.pass_element(&mut kept.kept, masters.len(), child)?;
                continue;
            };
            if let Some(unique) = &master.unique_id
                && !unique_ids.insert(unique.to_string())
            {
                self.notes
                    .warn("duplicate_master_unique_id", || format!("two masters have one UniqueID (master {}); they are not merged", master.id));
            }
            let at = masters.len();
            if self.master_index.insert_first(master.id, at) {
                self.notes.warn("duplicate_master_id", || format!("two masters have ID {}; the first is the one found", master.id));
            }
            let parsed = match master.rel_id.clone().as_deref() {
                None => None,
                    Some((target, whole)) => {
                        let parsed = self.parse_content_part(&target, true)?;
                        if parsed.is_some() {
                            // The part was read as this master's: its name is the master's, and the row is the master's too when it says no more than the
                            // master's fields do.
                            self.take_bytes(arc_str(target.len()))?;
                            master.part_name = Some(Arc::from(target.as_str()));
                            if whole {
                            }
                        }
                        parsed
                    }
                    None => None,
                },
            };
            if let Some(parsed) = &parsed {
                master.shapes = parsed.shapes.clone();
                master.connects = parsed.connects.clone();
                self.attach_rest(&mut master.ext, &parsed.ext)?;
                self.notes.report.stats.max_shapes_in_a_master =
                    self.notes.report.stats.max_shapes_in_a_master.max(parsed.shape_count.saturating_sub(parsed.markers));
            }
            self.masters_parsed.push(parsed);
            self.masters_read += 1;
            self.take_bytes(push_bytes(masters.len(), price::POINTER_BYTES))?;
            masters.push(Arc::new(master));
        }
