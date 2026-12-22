        if let Some(held) = &name {
            // The file's name is written once, for the style the shape has; a shape whose style differs from the one written under it takes a name of its own.
            let book = self.book.as_mut().ok_or(WriteError::Mismatch("a new shape without the styles of the part"))?;
            match book.held_styles.get(held) {
                Some(done) if *done == text => return Ok(Some(held.clone())),
                Some(_) => name = None,
                // A save into the file holds the name already (its style is the file's): the shape takes a style of its own, with the same kept properties.
                None if !self.work.model_path => name = None,
                None => {
                    book.held_styles.insert(held.clone(), text.clone());
                    self.put_style(text)?;
                    let book = self.book.as_mut().ok_or(WriteError::Mismatch("a new shape without the styles of the part"))?;
                    book.written.push(Written { name: held.clone(), family: Fam::Graphic, attrs, prop: 0 });
                    return Ok(Some(held.clone()));
                }
            }
        }
        let book = self.book.as_mut().ok_or(WriteError::Mismatch("a new shape without the styles of the part"))?;
        let fresh = book.names.next(Fam::Graphic);
        debug_assert!(name.is_none());
        let mut attrs = Vec::new();
        self.put_style(text)?;
        let book = self.book.as_mut().ok_or(WriteError::Mismatch("a new shape without the styles of the part"))?;
        book.written.push(Written { name: fresh.clone(), family: Fam::Graphic, attrs, prop: 0 });
        Ok(Some(fresh))
        .map(|k| {
            k.attrs
                .iter()
                .filter(|(ns, l, _)| !ops.iter().any(|o| o.ns == *ns && o.local == l.as_str()))
                .map(|(ns, l, v)| (*ns, l.as_str(), v.as_str()))
                .collect()
        })
        .unwrap_or_default();
