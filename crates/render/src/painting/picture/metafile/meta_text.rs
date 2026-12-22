        if self.limits.text_time.is_some_and(|limit| self.text_time > limit) {
            drawing.report.note(mf::Detail::CapReached, || "the time for text ran out".to_owned());
        }
        let symbol_missing = t.font.symbol && !self.fonts.has_family(&t.font.family);
        if symbol_missing {
            drawing.report.note(mf::Detail::FontMissing, || format!("a symbol font, {}", t.font.family));
        }
        let resolved = self.fonts.resolve(&t.font.family, FontStyle { bold: t.font.bold, italic: t.font.italic });
        let face = resolved.face.clone();
        if face.is_null() {
        }
        let chars: Vec<char> = t.text.chars().collect();
        if drawing.glyphs.saturating_add(chars.len()) > MAX_GLYPHS_PER_PICTURE {
            drawing.report.note(mf::Detail::CapReached, || "the glyphs of a metafile picture".to_owned());
        }
        // The characters of a frame are counted for every picture on it, as the text of shapes is.
        if self.text_chars.saturating_add(chars.len()) > self.limits.max_text_chars {
            drawing.report.note(mf::Detail::CapReached, || "the characters of text a frame lays out".to_owned());
        }
        // The glyphs are work, counted before they are painted.
        if !self.charge((chars.len() as u64).saturating_mul(WORK_PER_GLYPH), who) {
        }
        self.text_chars += chars.len();
        drawing.glyphs += chars.len();
        let mut found: HashMap<char, Option<(Face, u32)>> = HashMap::new();
        // Finding a face for letters the family lacks searches the database: the clock is looked at as it goes, and what is not found in time
        // is not drawn.
        let mut glyphs: Vec<Option<(Face, u32)>> = Vec::with_capacity(chars.len());
        let mut out_of_time = false;
        for (i, c) in chars.iter().enumerate() {
            if !out_of_time
                && i % 256 == 255
                && self.limits.text_time.is_some_and(|limit| self.text_time.saturating_add(self.clock.since(started)) > limit)
            {
                out_of_time = true;
                drawing.report.note(mf::Detail::CapReached, || "the time for text ran out while letters were looked for".to_owned());
            }
            let Some((gface, gid)) = g else { continue };
            let Some(outline) = self.caches.outline(gface, *gid) else { continue };
            let gu = gface.units_per_em().max(1.0);
            combined.extend((place * (*outline).clone()).elements().iter().copied());
        }
        if !combined.is_empty() {
        mf::Placement::Origins(o) => o.clone(),
        mf::Placement::Flow { origin, h_align } => {
            let total: f64 = shares.iter().sum();
            let k = match h_align {
                mf::HAlign::Left => 0.0,
                mf::HAlign::Center => 0.5,
                mf::HAlign::Right => 1.0,
            };
            let mut x = -total * k;
            shares
                .iter()
                .map(|a| {
                    let p = [origin[0] + right[0] * x, origin[1] + right[1] * x];
                    x += a;
                    p
                })
                .collect()
        }
