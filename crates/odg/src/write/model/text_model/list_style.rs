        let font = match &spec.font {
            Some(family) => Some(self.face_name(family.trim().trim_matches(|c| c == '\'' || c == '"').trim())?),
            None => None,
        };
        let scope = self
            .book
            .as_ref()
            .and_then(|b| b.auto.as_ref())
            .map(|a| a.scope)
            .ok_or(WriteError::Unsupported("a part with no office:automatic-styles to put a new style in"))?;
        let pfx = Pfx::of(&mut self.scopes, scope, self.work);
        let (t, st, fo) = (&pfx.text, &pfx.style, &pfx.fo);
        let unit = self.unit;
        let mut align = String::new();
        if let Some(x) = spec.ind_first {
            align.push_str(&format!(" {fo}:text-indent=\"{}\"", length(x)?));
        }
        if let Some(x) = spec.ind_left {
            align.push_str(&format!(" {fo}:margin-left=\"{}\"", length(x)?));
            format!(
                "<{st}:list-level-properties {t}:list-level-position-and-space-mode=\"label-alignment\"><{st}:list-level-label-alignment {t}:label-followed-by=\"listtab\"{align}/></{st}:list-level-properties>"
            )
        };
        }
        if let Some(x) = spec.size {
            face.push_str(&format!(" {fo}:font-size=\"{}\"", length(x)?));
        }
        let text_props = if face.is_empty() { String::new() } else { format!("<{st}:text-properties{face}/>") };
        if let Some(signature) = &signature {
            self.index_list_styles()?;
            if let Some(found) = self.texts.list_index.as_ref().and_then(|m| m.get(signature)).cloned() {
                if let Some(book) = self.book.as_mut()
                    && let Some(i) = book.find_def(&found, Fam::List)
                {
                    book.add_reference(i);
                }
                self.texts.lists.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the styles of a part", max: 0 })?;
