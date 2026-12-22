
/// The words of a picture that draws nothing, which is no EMF: see [`is_nothing_drawn`].

/// Whether `e` says the picture draws nothing (no painting record between the prologue and the end), rather than that it failed.
pub fn is_nothing_drawn(e: &ExportError) -> bool {
    matches!(e, ExportError::Encode(why) if why == NOTHING_DRAWN)
}

/// Writes the part `area` of `page` as an EMF, drawn within `limits`.
///
/// The renderer is the caller's: it holds the fonts the text is laid out in. Its paper colour and limits are put back as they were. Never
/// panics: a bug in drawing is an [`ExportError::Bug`], a cap passed an [`ExportError::TooLarge`] in the words, and nothing is
/// written.
pub fn export_area(
    renderer: &mut Renderer,
    doc: &Document,
    page: u32,
    area: &EmfArea,
    options: &EmfOptions,
    limits: Limits,
) -> Result<Exported, ExportError> {
    if doc.page(page).is_none() {
        return Err(ExportError::NoSuchPage(page));
    }
    let mut target = EmfTarget::new(area, options)?;
    let (width, height) = target.pixels();
    let skipped = draw_page_within(renderer, doc, page, options.paper, &mut target, limits)?;
    let bytes = target.finish()?;
    Ok(Exported { bytes, width, height, skipped })
}

