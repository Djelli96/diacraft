/// What the read found of the document's own parts as it went, to be put in the model when it is made.
#[derive(Default)]
pub(crate) struct Held {
    pub(crate) meta: Option<Meta>,
    pub(crate) settings: Option<Arc<RawElement>>,
}

impl Held {
    /// Holds the attributes of the root of the part `name` (the namespace declarations among them), charged first.
    pub(crate) fn root(&mut self, r: &mut Reader<'_>, name: &str, attrs: &[(String, String)]) -> Result<(), OdgError> {
        let (items, bytes) = pairs_cost(attrs);
        charge(r, ENTRY + items, name.len().saturating_add(bytes))?;
        r.saw_attrs(attrs.len());
        self.roots.push((Arc::from(name), raw_attrs(attrs)));
        Ok(())
    }
}

