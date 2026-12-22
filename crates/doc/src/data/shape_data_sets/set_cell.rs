/// One cell of a field: an element named after the cell, whose `result` attribute is the value as text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SetCell {
    pub name: Arc<str>,
    /// `None` for an element with no `result`.
    pub result: Option<Arc<str>>,
    /// The other attributes and the elements inside.
    pub kept: Kept,
}

        Ok(SetCell {
            name: Arc::clone(&el.name),
            result: el.attrs.get(RESULT).map(Arc::from),
            kept: Kept { raw: other_attrs(el, &[RESULT]), kept: read_children(el, |_| Ok(false))? },
        })
    }

        let result = self.result.as_deref().map(|r| [(RESULT, r)]);
        let result: &[(&str, &str)] = result.as_ref().map_or(&[], |r| &r[..]);
        element(&self.name, attrs_with(result, &self.kept.raw), Vec::new(), &self.kept.kept)
    }
}

