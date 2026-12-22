        for (name, value) in held {
            // A shape read from a file keeps its own `draw:text-style-name`; a new shape names the paragraph style the writer makes it.
            // The ids a shape of the file held are written as the file had them: the model path never copies a shape, and the id of a shape no connector names is no
            // less its own than one that is named.
            let own_id = matches!(name, "xml:id" | "draw:id");
            if (written.contains(&name) && !own_text_style && !own_id) || name == "draw:z-index" || name.starts_with("xmlns") {
                continue;
            }
            }
            let uri = match name.split_once(':') {
                // A name with no prefix is in no namespace, wherever it is written.
                None => None,
                    points.push(&placed.node);
                }
                diacraft_doc::RawNode::Text(t) if t.trim().is_empty() => {}
        }
        for node in points {
            let diacraft_doc::RawNode::Element(el) = node else { continue };
            Need::Bound(uri) | Need::Declare(uri) => Some(uri),
            Need::Unknown => None,
        // Worked out when the first such element is met, and once: a shape with none pays nothing.
        // A frame puts its title, listeners and glue points after its content; a custom shape written for a frame puts them where a custom shape does.
        for placed in kept.kept.iter() {
            match &placed.node {
                diacraft_doc::RawNode::Element(e)
                diacraft_doc::RawNode::Text(t) if t.trim().is_empty() => {}
                // A text, a comment or an instruction a shape kept beside its elements has no place in the element written: said.
        for (node, stood_after) in nodes {
            let diacraft_doc::RawNode::Element(el) = node else { continue };
                    }
                    // An element of a row that was taken away or edited is taken out; the row is given its own, below.
                    if stale {
                        continue;
                    }
                    if goes_before_text(uri.as_deref(), local_of(&el.name)) {
                    // A picture frame writes its own picture between the children that stood before the one it showed and those that stood after it.
                    if frame && kind == Kind::Picture && stood_after > 0 {
    let as_read = read.is_some();
    let mut out = KeptMarkup::default();
    // A save into the file writes none of what a new shape kept of its file but for an object, which is written as its own element again.
    }
    let Some(data) = n.shape.ext.get() else { return Ok(out) };
    let kept = &data.odf.kept;
    if kept.raw.is_empty() && kept.kept.is_empty() {
        return Ok(out);
    }
