    pub(in crate::stencil) fn definitions(&self) -> Vec<&'static IconDef> {
        match *self {
            Art::Tabler(def) => vec![def],
            Art::Pair(pair) => vec![pair.first, pair.second],
            Art::Own(_) => Vec::new(),
        }
    }
