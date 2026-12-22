pub(crate) fn resized_ordinal_of(id: &str) -> Option<u16> {
    RESIZED.binary_search_by_key(&id, |(held, _)| held).ok().and_then(|at| RESIZED.get(at)).map(|(_, ordinal)| *ordinal)
}

