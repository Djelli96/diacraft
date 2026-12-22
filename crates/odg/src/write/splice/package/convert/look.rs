            && child.end == child.open_end
            && !child.empty
        {
            (child.close_start, child.end) = (tag.start, tag.end);
        }
            return Err(WriteError::Mismatch("a start tag the conversion cannot read the attributes of"));
        }
            let name = text_at(bytes, a.name)?;
            let prefix = if name == "xmlns" { Some("") } else { name.strip_prefix("xmlns:") };
            if let Some(prefix) = prefix {
                let uri = unescape(bytes.get(a.value.0..a.value.1).unwrap_or_default());
                if tag.depth == 0 {
            local: local.to_owned(),
            start: tag.start,
            open_end: tag.end,
            close_start: tag.end,
            end: tag.end,
            empty,
        });
    }
        if uri == DRAW && matches!(local, "image" | "fill-image") {
            // An image that names no file is no picture to put inline: it is not kept.
                    return Err(WriteError::Limit { what: "pictures a conversion to a flat document may write inline", max: MOST_PICTURES as u64 });
                }
                let empty = tag.kind == TagKind::Empty;
                if !empty {
                    // One open image for each image kept at most, and no more than the depth the scan allows.
                    end: tag.end,
                    empty,
                    qname: tag.name.to_owned(),
                    fill: local == "fill-image",
                    has_data: false,
                    return Err(WriteError::Limit { what: "href attributes in a part", max: 4_000_000 });
                }
/// The URI `prefix` is bound to in the stack of bindings.
fn uri_of<'a>(bound: &'a HashMap<String, Vec<String>>, prefix: &str) -> Option<&'a str> {
    bound.get(prefix).and_then(|stack| stack.last()).map(String::as_str)
}

