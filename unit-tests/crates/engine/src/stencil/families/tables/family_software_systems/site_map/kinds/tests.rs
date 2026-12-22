pub(in crate::stencil) fn known() -> impl Iterator<Item = &'static str> {
    NAMES.iter().map(|(stem, _)| *stem)
}
