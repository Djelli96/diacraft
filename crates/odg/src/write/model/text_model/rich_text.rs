        let mut made_list: Option<String> = None;
        let limit = self.list_limit();
        for (k, para) in model.paras.iter().enumerate() {
            self.work.charge_steps(1 + para.stretches.len() + para.inlines.len())?;
            let h = matched.get(k).and_then(Option::as_ref);
            if k > 0 {
                plain.push('\n');
            }
            // The paragraph's characters are copied twice more, for what the file reads as and for the check of the bytes made.
            self.work.charge_copy(para.chars.len().saturating_mul(2), self.limits)?;
            plain.push_str(&para.chars);
            // The row of the paragraph, and whether the file said what the model says of it.
            let pp = para_rows.props(para.pp);
            facts.used_para.insert(para.pp);
            facts.native &= !pp.as_ref().is_some_and(|(_, lossy)| *lossy);
            if pp.is_some() && !h.is_some_and(|h| h.row_holds) {
                facts.native = false;
            }
            let pp_props = pp.as_ref().map(|(p, _)| p);
            let list_depth = match h.filter(|h| h.row_holds) {
                Some(h) => h.para.levels.len(),
                None => usize::from(pp_props.is_some_and(|p| p.bullet)),
            };
            let written = self.paragraph(
                &Ctx { para, held: h, pp: pp_props, pp_row: para_rows.row(para.pp), page, pfx, text_prefix: &pfx.text, list_depth },
            )?;
            // The lists round it.
            let want = self.levels_for(h, pp_props, page, pfx, &mut made_list, limit)?;
            if written.checked {
                read.push((k, para.chars.clone()));
            }
            out.push_str(&written.xml);
        }
    let mut field_rows: HashMap<u32, &Row> = HashMap::new();
    for section in sheet.sections.iter().filter(|s| s.name.as_str() == "Field") {
        for row in section.rows.iter() {
            if let Some(ix) = row.ix {
                field_rows.entry(ix).or_insert(row);
            }
        }
    }
        native: !model.carriage_returns && !model.unsaid_parts && model.fields_as_text == 0,
        used_para: HashSet::new(),
        used_char: HashSet::new(),
        used_field: HashSet::new(),
        as_text: model.fields_as_text,
        crossing: ignored_runs,
    };
    facts.native &= para_rows.ixs().all(|ix| facts.used_para.contains(&ix));
    facts.native &= char_rows.ixs().all(|ix| facts.used_char.contains(&ix));
    facts.native &= field_rows.keys().all(|ix| facts.used_field.contains(ix));
