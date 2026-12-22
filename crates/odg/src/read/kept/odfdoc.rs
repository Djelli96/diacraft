
/// Ends the document's ODF data: the fill images' bytes are read, and what was gathered goes into the document's slot (`Document.ext.odf`), charged before the slot is made.
/// A document that holds none has no slot. Gives the names of the package entries a fill image's bytes are, which are not also parts of the model.
pub(crate) fn finish(
    r: &mut Reader,
    doc: &mut diacraft_doc::Document,
    mut data: DocData,
    package: Option<&Package>,
) -> Result<HashSet<String>, OdgError> {
    let entries = data.load_fill_images(r, package)?;
    if data.definitions.is_empty() && data.styles.is_empty() && data.layers.is_empty() {
        return Ok(entries);
    }
    let slot = &mut doc.ext.make_mut().odf;
    slot.definitions = data.definitions;
    slot.styles = data.styles;
    slot.layers = data.layers;
    Ok(entries)
