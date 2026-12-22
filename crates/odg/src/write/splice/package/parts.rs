//! Where a save reads the parts of a drawing from, whether the drawing is a package or a flat document.
//!
//! in the one document: the document's bytes are the bytes of either part, scanned as the kind that is asked for. [`Source`] is the original a save reads its
//! parts from, and [`Made`] the drawing a save has made, opened to be checked; both give a part by its package name and cost, for a package, what they always did.

/// The bytes of the part `name` of an opened package: `None` when the package has no such file.
fn package_part<'a>(opened: &mut Opened<'_>, name: &str, work: &mut WriteWork) -> Result<Option<Cow<'a, [u8]>>, WriteError> {
    let Some(at) = opened.archive.position(name) else { return Ok(None) };
    let bytes = opened.archive.inflate(at, &mut work.package).map_err(WriteError::Package)?;
    Ok(Some(Cow::Owned(bytes)))
}

