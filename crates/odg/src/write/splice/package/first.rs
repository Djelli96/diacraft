use crate::limits::Limits;
use crate::package::{MANIFEST_PATH, Opened};

/// The package of `opened` with `thumbnail` added and its manifest row, and the kind `retype` states written when there is one; every other entry is copied as
pub(crate) fn copy_with_thumbnail(
    opened: &mut Opened<'_>,
    thumbnail: &[u8],
    retype: Option<Retype>,
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<(Vec<u8>, Vec<SaveNote>), WriteError> {
    let mut changes = Changes::default();
    if let Some(retype) = retype {
        media::state_mimetype(opened, retype.variant, &mut changes);
    }
    changes.add.push((THUMBNAIL.to_owned(), thumbnail.to_vec(), Method::Deflated));
    // The manifest: a row for the picture unless it lists one, and the root row's text when the kind changes. One scan, one splice.
    let rows: Vec<(String, String)> =
        if opened.manifest.entry(THUMBNAIL).is_some() { Vec::new() } else { vec![(THUMBNAIL.to_owned(), "image/png".to_owned())] };
    let root_media = retype.filter(|r| r.root).map(|r| r.variant.media_type());
    if !rows.is_empty() || root_media.is_some() {
        let bytes = std::mem::take(&mut opened.manifest_bytes);
        let mut manifest = Manifest::scan(&bytes, limits, work)?;
        if let Some(media) = root_media {
            manifest.state_root_media(media)?;
        }
        changes.replace.insert(MANIFEST_PATH.to_owned(), manifest.edit(&HashSet::new(), &rows, limits, work)?);
        opened.manifest_bytes = bytes;
    }
    let made = archive::assemble(opened, &changes, limits, work)?;
    if let Some(retype) = retype {
        media::check_made(&made, retype, limits, work)?;
    }
    check_made(&made, thumbnail, limits, work)?;
    let notes = if opened.signed { vec![SaveNote::SignatureStale] } else { Vec::new() };
    Ok((made, notes))
}

/// Checks the package the save made: it opens, holds the thumbnail with the size of the bytes that were passed, and the manifest lists it (a manifest that
/// listed it twice already is the file's own, kept as it is).
fn check_made(bytes: &[u8], thumbnail: &[u8], limits: &Limits, work: &mut WriteWork) -> Result<(), WriteError> {
    let made = crate::package::open(bytes, limits, &mut work.package).map_err(|e| WriteError::SelfCheck(format!("{e} ({})", e.class())))?;
    let held = made.archive.position(THUMBNAIL).and_then(|at| made.archive.entries().get(at)).map(|e| e.size);
    let listed = made.manifest.entry(THUMBNAIL).is_some();
    if held != Some(thumbnail.len() as u64) || !listed {
        return Err(WriteError::SelfCheck("the package made does not hold the thumbnail and list it in its manifest".to_owned()));
    }
    Ok(())
}

#[cfg(test)]
