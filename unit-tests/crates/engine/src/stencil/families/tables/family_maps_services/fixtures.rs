pub(in crate::stencil) fn joining_ties(spec: &MasterSpec) -> Option<Vec<&'static str>> {
    let duct = extra_of(spec)?.duct.filter(|duct| duct.joins)?;
    Some(duct.ties.iter().filter(|(_, cell)| *cell == "Height").map(|(row, _)| *row).collect())
}

/// Whether `id` is a master of this family.
