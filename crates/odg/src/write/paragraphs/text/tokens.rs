
use diacraft_container::xml_scan::{AttrSpan, tag_attributes};

        let closing = tag.starts_with('/');
        let name = tag.trim_start_matches('/').split(|c: char| c.is_whitespace() || c == '/').next().unwrap_or_default();
        } else {
            let prefix = name.split_once(':').map_or("", |(p, _)| p);
            let wanted = format!("{prefix}:style-name");
            let mut spans: Vec<AttrSpan> = Vec::new();
        // The characters it shows, and no element inside it.
        let (chars, end) = if empty {
            (Vec::new(), close)
        } else {
        // The count is clamped to 1 to the reader's bound, as the reader clamps it; no string is made of it here.
        // The attribute is found by the parser of start tags, in either quote and with the references of its value resolved.
        let prefix = name.split_once(':').map_or("", |(p, _)| p);
        let wanted = format!("{prefix}:c");
        let mut spans: Vec<AttrSpan> = Vec::new();
