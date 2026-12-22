            document_stamp: None,
            copied: 0,
            inflated: 0,
            ahead: 0,
            failure: None,
        if !preview.starts_with(&PNG_SIGNATURE) {
            return Err(NativeError::Unwritable("the preview is not a PNG picture"));
        }
        if preview.len() > PREVIEW_MAX {
            return Err(NativeError::TooLarge("the preview picture is larger than a preview may be"));
        }
    }
    // A part of format `native` that holds a blob for kept content (5.3) is a `part` element of the document part, which names the blob under the number the content names; the
    // others are the parts of unknown roles.
    let is_native = |p: &&Arc<Part>| p.format == Format::Native && p.kept_blob().is_none();
    let mut natives: Vec<Native> = Vec::new();
    for part in doc.parts.iter().filter(is_native) {
        natives.push(native_of(part, limits)?);
    }
    // The parts of unknown roles are written at their own paths and not as `part` elements of the document part (3.14): the codec never sees them.
        Cow::Borrowed(doc)
    } else {
        let mut copy = doc.clone();
        copy.parts = SharedVec::from_vec(doc.parts.iter().filter(|p| !is_native(p)).cloned().collect());
        Cow::Owned(copy)
    };
