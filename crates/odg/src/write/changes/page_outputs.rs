/// What the splice of a part keeps of each page it applies (the new shapes of a page the save adds included), for the checks of the bytes made and the new index.
#[derive(Default)]
pub(crate) struct PageOutputs {
    /// Each page changed: its place in the model and its new index.
}

impl PageOutputs {
    /// Takes what the application of one page's changes left: `at` is the page's place in the part's scan and its place among the part's pages after the save,
    /// `original` says the page is one the file has (a page the save adds has no element to say what is gone of).
        for (ordinal, attrs) in &done.new_tags {
            self.new_tags.extend(attrs.iter().filter(|_| *ordinal != 0).map(|(ns, local)| EditedTag {
                kind,
                page: now_at,
                ordinal: *ordinal,
                ns: *ns,
                local,
            }));
        }
        if original {
            self.gone.insert(u32::try_from(scan_at).unwrap_or(u32::MAX), done.gone);
            self.new_ords.insert(scan_at, done.new_ord);
        }
        self.applied.push((diff.page_at, done.shapes));
    }
        // A new connector's targets are given ids of the form `id` and a number above the largest the part holds; a page's shapes take as many as there are connections
        // at most, and the next page's go on from there, so that no id is given twice in a part that several pages changed.
        editor.max_id = editor.max_id.saturating_add(diff.new_connects.len() as u64).saturating_add(diff.glue.len() as u64);
        for change in diff.shapes.iter().filter(|c| c.text.is_some()) {
            let now = done.new_ord.get(change.ord as usize).copied().unwrap_or(0);
            let paras: Vec<(usize, String)> = change.text.iter().flat_map(|t| t.written()).collect();
            if now != 0 {
                if let Some(t) = &change.text {
                    self.read_back.push(ReadBack { page_at: diff.page_at, ordinal: now, paragraphs: t.new.len(), written: paras.clone() });
                }
                self.texts.push((now_at, now, paras));
            }
        }
        for (ord, styles) in std::mem::take(&mut editor.inserted) {
            let now = done.new_ord.get(ord as usize).copied().unwrap_or(0);
            if now != 0 {
                self.inserted.push((now_at, now, styles));
            }
        }
        for (ord, expect) in std::mem::take(&mut editor.zero) {
            let now = done.new_ord.get(ord as usize).copied().unwrap_or(0);
            if now != 0 {
                self.zero.push((now_at, now, expect));
            }
        }
        for (ord, attrs) in std::mem::take(&mut editor.kid_edits) {
            let now = done.new_ord.get(ord as usize).copied().unwrap_or(0);
            if now != 0 {
                self.kid_edits.push((now_at, now, attrs));
            }
        }
        // The shapes of the file an edit gave a tier 2 are read back as the new shapes are (a duplicate `ID` written by an edit reads the shape as a copy, and is
        // refused, never saved).
        for (ord, carried) in std::mem::take(&mut editor.tier2_edited) {
            let now = done.new_ord.get(ord as usize).copied().unwrap_or(0);
            if now != 0 {
                self.tier2.push((diff.page_at, now, carried));
            }
        }
            if ordinal != 0 {
                self.texts.push((now_at, ordinal, paras));
            }
        }
            if ordinal != 0 {
                self.kid_edits.push((now_at, ordinal, attrs));
            }
        }
        // The ends of connectors of the file that were glued or taken off their shapes: where each connector and each shape it is glued to stands after the save (a shape the model made
        // stands after the elements of the file, at the place its number among the new shapes gives).
        if !diff.glue.is_empty() {
            // Not `new_ord.len() - diff.new.len()`: the figures of groups are numbered after the new shapes.
            let pseudo = done.first_new;
            let new_at: HashMap<u32, usize> = diff.new.iter().enumerate().map(|(k, n)| (n.shape.id, k)).collect();
            for edit in &diff.glue {
                let Some(connector) = done.new_ord.get(edit.ord as usize).copied().filter(|o| *o != 0) else { continue };
                let to = match edit.to {
                    None => None,
                    Some(to) => {
                        let after = match to.at {
                            compare::Joined::Ord(o) => done.new_ord.get(o as usize).copied(),
                            compare::Joined::New(id) => new_at.get(&id).and_then(|k| done.new_ord.get(pseudo.saturating_add(*k))).copied(),
                        };
                        match after.filter(|o| *o != 0) {
                            Some(o) => Some((o, to.part)),
                            None => continue,
                        }
                    }
                };
                self.glued.push(GluedBack { page_at: diff.page_at, connector, start: edit.start, to });
            }
            // The ends of a group whose side ids the save changed are read back too: they stand as the model has them.
            let after = |o: u32| done.new_ord.get(o as usize).copied().filter(|n| *n != 0);
            for end in diff.renumber.iter().filter(|end| end.id.is_some()) {
                let (Some(connector), Some(target)) = (after(end.ord), after(end.target)) else { continue };
                self.glued.push(GluedBack { page_at: diff.page_at, connector, start: end.start, to: Some((target, end.row.saturating_add(100))) });
            }
        }
