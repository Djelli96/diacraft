
use std::collections::HashSet;

use diacraft_container::zip::Method;

use crate::limits::Limits;
use crate::package::{MANIFEST_PATH, Opened};
    if rows.is_empty() && row_removals.is_empty() && root_media.is_none() {
        return Ok(());
    }
    opened: &mut Opened<'_>,
    options: &WriteOptions,
    version: Option<&str>,
    work: &mut WriteWork,
) -> Result<(), WriteError> {
    let limits = &options.limits;
    // The generator, unless the model writer says the content is as it was read and the package it made holds the generator the model holds.
    // A `meta.xml` the save wrote from the model (an edit of the title or the properties) is stamped as the file's own would be.
    let written =
        changes.replace.get_mut("meta.xml").or_else(|| changes.add.iter_mut().find(|(name, _, _)| name == "meta.xml").map(|(_, bytes, _)| bytes));
    if let Some(bytes) = written {
        match meta::with_generator(bytes, options.modified.as_deref(), limits, work)? {
            Some(new) => *bytes = new,
            None => notes.push(SaveNote::MetaNotUpdated),
        }
    } else {
        match opened.archive.position("meta.xml") {
            // The model writer wrote `meta.xml` as the model holds it: it is left as it is.
            Some(_) if work.keep_meta => {}
            Some(at) => {
                let bytes = opened.archive.inflate(at, &mut work.package).map_err(WriteError::Package)?;
                match meta::with_generator(&bytes, options.modified.as_deref(), limits, work)? {
                    Some(new) => {
                        changes.replace.insert("meta.xml".to_owned(), new);
                    }
                    None => notes.push(SaveNote::MetaNotUpdated),
                }
            }
            None => {
                changes.add.push(("meta.xml".to_owned(), meta::new_meta(version, options.modified.as_deref()).into_bytes(), Method::Deflated));
                rows.push(("meta.xml".to_owned(), "text/xml".to_owned()));
            }
        }
    }
    // The thumbnail.
    if let Some(png) = &options.thumbnail {
        if opened.archive.position(meta::THUMBNAIL).is_some() {
            changes.replace.insert(meta::THUMBNAIL.to_owned(), png.clone());
        } else {
            changes.add.push((meta::THUMBNAIL.to_owned(), png.clone(), Method::Deflated));
            // A manifest that lists the thumbnail already (and has no entry for it: a row for a file the package lacks stays) gets no second row, as a first
            // save gives it none (`first.rs`).
            if opened.manifest.entry(meta::THUMBNAIL).is_none() {
                rows.push((meta::THUMBNAIL.to_owned(), "image/png".to_owned()));
            }
        }
    }
    // The kind asked for, when it is not the file's own, is stated in `mimetype` and in the manifest's root row below; a `mimetype` that is
    // not as R2 asks is written as it asks, with the media type the package says it is.
    match changes.retype {
        None if !opened.mimetype_regular => changes.mimetype.clone_from(&opened.media_type),
        None => {}
    }
    // The files the manifest omitted get a row, after the last. The names queued are kept in a set: a look through the rows for each entry
    // is quadratic in the entries.
    let mut probes = 0u64;
    {
        let mut queued: HashSet<Counted<String>> = rows.iter().map(|(n, _)| Counted(n.clone())).collect();
        let dropped: HashSet<Counted<&str>> = changes.remove.iter().map(|n| Counted(n.as_str())).collect();
        let listed: HashSet<Counted<&str>> = opened.manifest.entries.iter().map(|e| Counted(e.full_path.as_str())).collect();
        for entry in opened.archive.entries().iter().filter(|e| !e.folder) {
            probes += 1;
            let named = entry.name == "mimetype" || entry.name.starts_with("META-INF/") || dropped.contains(&Counted(entry.name.as_str()));
            if named {
                continue;
            }
            probes += 1;
            if !listed.contains(&Counted(entry.name.as_str())) {
                probes += 1;
                if queued.insert(Counted(entry.name.clone())) {
                    rows.push((entry.name.clone(), media_for(&entry.name).to_owned()));
                }
            }
        }
    }
    work.manifest_probes = work.manifest_probes.saturating_add(probes);
    let bytes = std::mem::take(&mut opened.manifest_bytes);
    let mut manifest = Manifest::scan(&bytes, limits, work)?;
    if let Some(media) = root_media {
        manifest.state_root_media(media)?;
    }
    // A manifest the reader would refuse is no manifest to write: the rows that were added (a picture's, a file the manifest omitted) may take it past its cap.
    if edited_manifest.len() as u64 > limits.max_manifest_bytes {
        return Err(WriteError::Limit { what: "bytes in the manifest", max: limits.max_manifest_bytes });
    }
    changes.replace.insert(MANIFEST_PATH.to_owned(), edited_manifest);
    opened.manifest_bytes = bytes;
    Ok(())
