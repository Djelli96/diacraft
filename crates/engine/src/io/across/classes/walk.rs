        self.steps = self.steps.saturating_add(u64::try_from(n).unwrap_or(u64::MAX)).saturating_add(1);
        if self.steps > MAX_STEPS { Err(TOO_BIG) } else { Ok(()) }
    }

        let Kept { raw, kept } = kept;
        if !raw.is_empty() || !kept.is_empty() {
            self.classes.add(class);
        }
    }

    /// A slot of `Kept` that held something of another format than VSDX: the class it is for. What a newer DiaCraft wrote is unknown.
        if let Some(data) = slot.get() {
            let diacraft_doc::ExtData { odf, vsdx: _, native } = data;
            self.kept(odf, class);
        }
    }

    /// The class a held value of one group is in; a fill's is told by what it says it fills with.
    fn held(&mut self, group: HeldGroup, attrs: &RawAttrs) {
        let class = match group {
            HeldGroup::Fill => match attrs.iter().find(|(name, _)| name.rsplit_once(':').map_or(*name, |(_, local)| local) == "fill").map(|(_, v)| v)
            {
        if let Some(data) = row.ext.get() {
            let diacraft_doc::ExtData { odf, vsdx: _, native } = data;
            let OdfRow { kept, style_name, held } = odf;
            self.kept(kept, other);
            if style_name.is_some() {
        if let Some(extra) = &cell.extra {
            self.slot_kept(&extra.ext, other);
        }
    }

    /// A sheet: its slot, its sections' and rows' slots and its cells', named `other` unless a finer word fits.
        if !self.sheets.insert(std::ptr::from_ref(sheet).addr()) {
            return Ok(());
        }
        self.step(sheet.cells.len())?;
        self.slot_kept(&sheet.ext, other);
        for cell in sheet.cells.values() {
            self.cell(cell, other);
        }
        for section in &sheet.sections {
            self.step(section.rows.len().saturating_add(section.cells.len()))?;
            self.slot_kept(&section.ext, other);
            for cell in section.cells.values() {
                self.cell(cell, other);
            }
            for row in section.rows.iter() {
                self.row(row, other);
                for cell in row.cells.values() {
                    self.cell(cell, other);
                }
            }
        }
        Ok(())
    }

    fn text(&mut self, text: &diacraft_doc::Text) {
        for part in &text.parts {
            if matches!(part, TextPart::OdfRaw(_)) {
            }
        }
        if let Some(data) = text.ext.get() {
            let diacraft_doc::ExtData { odf, vsdx: _, native } = data;
            let OdfText { kept, paragraphs } = odf;
        }
    }

    fn shape(&mut self, shape: &Shape) -> Result<(), &'static str> {
        self.step(1)?;
        if let Some(data) = shape.ext.get() {
            let diacraft_doc::ExtData { odf, vsdx: _, native } = data;
            let OdfShape { kept, style_name, held, units } = odf;
            }
            for h in held {
                self.held(h.group, &h.attrs);
            }
            if !units.is_empty() {
        self.step(1)?;
        if let Some(data) = page.ext.get() {
            let diacraft_doc::ExtData { odf, vsdx: _, native } = data;
            let OdfPage { kept, master_page, layout, master_page_attrs, layout_props, drawing_page_style, units, stamp: _ } = odf;
            if master_page.is_some()
                || layout.is_some()
                || !master_page_attrs.is_empty()
                || !layout_props.is_empty()
                || drawing_page_style.is_some()
                || !units.is_empty()
            {
        self.step(1)?;
        if let Some(data) = style.ext.get() {
            let diacraft_doc::ExtData { odf, vsdx: _, native } = data;
            let OdfStyle { kept, name, display_name, parent, family, unmapped, units, held, text_held } = odf;
            if name.is_some()
                || display_name.is_some()
                || parent.is_some()
                || family.is_some()
                || !unmapped.is_empty()
                || !units.is_empty()
                || !text_held.is_empty()
            {
