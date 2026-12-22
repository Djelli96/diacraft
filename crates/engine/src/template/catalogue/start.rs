#[derive(Clone, Copy, Debug)]
pub struct Start {
    pub units: Units,
    /// Empty for a template without a reference file. Never used as a path.
    pub import_key: &'static str,
    pub stencils: &'static [&'static str],
    pub page: PageSpec,
    pub following: &'static [PageSpec],
    pub grid: bool,
    pub dynamic_grid: bool,
}

impl Start {
    pub fn pages(&self) -> impl Iterator<Item = &PageSpec> {
        std::iter::once(&self.page).chain(self.following)
    }
}
