pub(crate) fn candidates_of(reader: &Reader<'_>, top: &ShapeRef, layers: &HiddenLayers, budget: &mut usize) -> Found {
    walk(reader, top, None, layers, &|_| true, budget, None)
}

