    let whitespace = prefix.bytes().all(|b| matches!(b, b' ' | b'\t' | b'\n' | b'\r'));
    if clipped && whitespace {
        // The unread suffix decides whether this stretch is indentation.
    }
    // A stretch of the file's own indentation between markers draws nothing.
    let indent = whitespace && prefix.contains('\n') && prefix.contains(' ');
