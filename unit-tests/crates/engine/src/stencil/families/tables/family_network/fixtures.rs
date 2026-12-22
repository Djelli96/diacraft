pub(in crate::stencil) fn arm_places(id: &str) -> Vec<usize> {
    let Some((facts, extra)) = facts_of(id) else { return Vec::new() };
    if extra.arms == 0 {
        return Vec::new();
    }
    facts.handles.iter().enumerate().filter(|(_, handle)| handle.glue && handle.name.is_none()).map(|(at, _)| at).collect()
}

/// The ids of the family's spec masters, in each stencil's order.
