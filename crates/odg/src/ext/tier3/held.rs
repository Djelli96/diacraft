    t: &'a Tier2,
    text_removed: bool,
    name_removed: bool,
    name_u_removed: bool,
        let mut h = Held {
            t,
            text_removed: false,
            name_removed: false,
            name_u_removed: false,
            sections: HashMap::with_capacity(t.sections.len()),
            sections_removed: HashSet::new(),
            cells: &t.cells,
            cells_removed: HashSet::new(),
        };
        for s in &t.sections {
            h.sections.entry((s.name.as_str(), s.ix)).or_insert(s);
        }
        for g in &t.gone {
            match g {
                Gone::Text => h.text_removed = true,
                Gone::Name => h.name_removed = true,
                Gone::NameU => h.name_u_removed = true,
                Gone::Section(k) => {
                    h.sections_removed.insert((k.name.as_str(), k.ix));
                }
                Gone::Cell(n) => {
                    h.cells_removed.insert(n.as_str());
                }
            }
        }
        h
    }

    /// Whether the tier 2 holds the item `key` stands for: the item itself, or the removal of what the markup would give. **The formatting of the text is held by the text, and by the text's rows that
    /// ride without it**: a text the file says in its characters has its `Character`, `Paragraph` and `Field` rows carried when the markup cannot say them whole, and they
    /// were put over the markup's with no judge, so a bold turned on or off in LibreOffice was not seen (12 of 18 files of the VSDX direction).
        match key {
            Key::Text => self.t.text.is_some() || self.text_removed,
            Key::Format => self.t.text.is_some() || self.text_removed || self.t.carries_text_rows(),
            Key::Name => self.t.name.is_some() || self.t.name_u.is_some() || self.name_removed || self.name_u_removed,
            Key::Master => self.t.master.is_some() || self.t.master_shape.is_some(),
            Key::Vsdx => self.t.vsdx.is_some(),
            Key::Foreign => self.t.foreign.is_some(),
            Key::Section(k) => self.sections.contains_key(&(k.name.as_str(), k.ix)) || self.sections_removed.contains(&(k.name.as_str(), k.ix)),
            Key::Cell(name) => self.cells.contains_key(name.as_str()) || self.cells_removed.contains(name.as_str()),
        }
    }

    /// The keys of the items it holds that rest on native outputs, each once: the text, the names, the link to a master, each `Geometry` section (carried or
    /// removed), and each cell that is fingerprinted.
        let mut keys: Vec<Key> = Vec::new();
        for key in [Key::Text, Key::Format, Key::Name, Key::Master, Key::Vsdx, Key::Foreign] {
            if self.holds(&key) {
                keys.push(key);
            }
        }
        let mut seen: HashSet<Option<u32>> = HashSet::new();
        let geometry = self.sections.keys().chain(self.sections_removed.iter()).filter(|(name, _)| *name == OUTLINE_SECTION);
        for (_, ix) in geometry {
            if seen.insert(*ix) {
                keys.push(Key::Section(SectionKey::new(OUTLINE_SECTION, *ix)));
            }
        }
        let mut cells: HashSet<&str> = HashSet::new();
        for name in self.cells.keys().map(diacraft_doc::CellName::as_str).chain(self.cells_removed.iter().copied()) {
            if (is_fingerprinted_cell(name) || is_shadow_cell(name)) && cells.insert(name) {
                keys.push(Key::Cell(name.to_owned()));
            }
        }
        keys
    }

    /// The text's rows it carries and the ones it takes out, in one order: what the formatting of a text that rides as its rows is made of.
    fn text_rows(&self) -> Vec<(&'a str, Option<u32>, Option<&'a Section>)> {
        let mut rows: Vec<(&str, Option<u32>, Option<&Section>)> = self
            .sections
            .iter()
            .filter(|((name, _), _)| TEXT_ROWS.contains(name))
            .map(|((name, ix), section)| (*name, *ix, Some(Arc::as_ref(*section))))
            .chain(self.sections_removed.iter().filter(|(name, _)| TEXT_ROWS.contains(name)).map(|(name, ix)| (*name, *ix, None)))
            .collect();
        rows.shared_sort_by(|a, b| (a.0, a.1, a.2.is_some()).cmp(&(b.0, b.1, b.2.is_some())));
        rows
    }

    /// Whether the item `key` stands for is not what `was` held.
        let (t, w) = (self.t, was.t);
        match key {
            // The parts only: the `.odg` data in a text's slot is no part of what tier 2 carries.
            Key::Text => t.text.as_ref().map(|x| &x.parts) != w.text.as_ref().map(|x| &x.parts) || self.text_removed != was.text_removed,
            // The formatting is the text's and its rows': either changed is a change of it.
            Key::Format => {
                t.text.as_ref().map(|x| &x.parts) != w.text.as_ref().map(|x| &x.parts)
                    || self.text_removed != was.text_removed
                    || self.text_rows() != was.text_rows()
            }
            Key::Name => {
                t.name != w.name || t.name_u != w.name_u || self.name_removed != was.name_removed || self.name_u_removed != was.name_u_removed
            }
            Key::Master => t.master != w.master || t.master_shape != w.master_shape,
            Key::Vsdx => t.vsdx != w.vsdx,
            Key::Foreign => t.foreign != w.foreign,
            Key::Section(k) => {
                let at = (k.name.as_str(), k.ix);
                self.sections.get(&at).copied() != was.sections.get(&at).copied()
                    || self.sections_removed.contains(&at) != was.sections_removed.contains(&at)
            }
            Key::Cell(name) => {
                let n = name.as_str();
                self.cells.get(n) != was.cells.get(n) || self.cells_removed.contains(n) != was.cells_removed.contains(n)
            }
        }
    }
}
