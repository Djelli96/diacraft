//! (a shape moved) rewrites DiaCraft's part from the drawing, and **the object's file, which the drawing holds and the file does not carry, rode along a second time** beside the embedding.
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

        assert!(
            matches!(without_parts(Cow::Borrowed(&doc), &named(&["Object 1"])), Cow::Borrowed(_)),
            "the only part of that name is the file's own"
        );
}
