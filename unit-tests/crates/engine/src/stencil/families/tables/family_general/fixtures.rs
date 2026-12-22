    // The connectors Blocks shares are their own stencil's masters.
    FIGURES.iter().flat_map(|(facts, _)| facts.iter()).filter(|f| !f.id.starts_with("connectors.")).map(|f| f.id)
}

/// The ids of the General batch's own masters whose specs record a US size beside the metric one: exactly the ones with a variant for each.
    // The connectors Blocks shares are their own stencil's masters.
    FIGURES.iter().flat_map(|(facts, _)| facts.iter()).filter(|f| !f.id.starts_with("connectors.") && f.us_in.is_some()).map(|f| f.id).collect()
}

