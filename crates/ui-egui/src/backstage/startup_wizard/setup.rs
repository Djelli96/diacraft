impl Setup {
    pub(crate) fn new(app: &DiacraftApp, id: &str, units: Units, existing: Option<(u32, u64)>) -> Option<Self> {
        let spec = template::find(id)?;
        let kind = StartupWizard::for_template(spec)?;
        let body: Box<dyn Body> = match kind {
            other => Box::new(other),
        };
        Some(Self {
            spec,
            body,
            units: spec.start(units).units,
            error: None,
            job: None,
            failed: Vec::new(),
            existing,
            scope: diacraft_engine::file_access::ScopeHandle::capture(),
        })
    }

    /// Feature dialogs supply {input: ...} here once their source and mapping are ready.
        json!({"template": self.spec.id, "units": self.units.word(), "wizard": completion})
    }
}
