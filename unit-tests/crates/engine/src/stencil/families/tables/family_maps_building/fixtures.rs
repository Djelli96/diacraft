pub(in crate::stencil) fn measures(spec: &MasterSpec) -> bool {
    extra_of(spec).is_some_and(|extra| extra.measure)
}

