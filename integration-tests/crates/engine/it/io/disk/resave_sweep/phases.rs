    let payloads = payloads();
    // Whether a Save As has written a file in this chain: the rule is about what comes after one, and a failure before it is said apart (`Failure::outside`).
        let name = path.file_name().unwrap().to_str().unwrap().to_owned();
        let bytes = files.dir.read(&name);
        Current { name, bytes, absent: Vec::new(), macro_free: false, ours: false }
            // (`drop_objects` and `drop_macros` leave out what is of the other format, or what the type cannot hold: a VSDX file's own embedding stays in a VSDX type, and an
            // `.odg`'s own object in an `.odg`. What the Save As left out is `absent`, which every later save into the file keeps out.)
            let macro_free = matches!(extension, "vsdx" | "vstx" | "vssx");
            let made = Current { name, bytes, absent, macro_free, ours: true };
        }
        Some(file) => {
            // The session's own additions, never saved yet: a Save writes them.
        let ok = match edit {
            Edit::Move => {
                let want = id.and_then(|id| pin_of(now, id)).unwrap();
            }
            Edit::Text => all_shapes(there).iter().any(|shape| plain(shape).contains(&text)),
            Edit::Delete => there.pages.get(0).unwrap().shapes.len() == now.pages.get(0).unwrap().shapes.len(),
            Edit::Picture => {
                all_shapes(there)
                    .iter()
                    .any(|shape| shape.foreign.as_ref().and_then(|f| f.picture.as_ref()).is_some_and(|m| &*m.bytes == bytes.as_slice()))
            }
        };
        if !ok {
    // A text goes on a shape that holds one in every format: not a group, a picture or an object frame (an `.odg` holds no text of a graphic frame, and an `.odg`'s group's own
    // text is not written yet), and not the box whose paragraph holds a link (the word `site`: an `.odg` keeps no link in a paragraph it edits, the open question Q4). Each is
    // refused in words by the writer of an `.odg`, in any session, and is no save's to answer for.
    let top: Vec<u32> = doc
        .pages
        .get(0)
        .unwrap()
        .shapes
        .iter()
        .filter(|shape| edit != Edit::Text || (shape.children.is_empty() && shape.foreign.is_none() && !plain(shape).contains("site")))
        // A move moves a shape of two dimensions: a connector stays on what it is glued to, and the `.odg` reader places one by its glue (a connector whose other end's shape was
        // deleted is read back from an `.otg` elsewhere than the drawing has it: a question of connectors, said in the report, and no save's).
        .filter(|shape| edit != Edit::Move || shape.sheet.cell("BeginX").is_none())
        .map(|shape| shape.id)
        .collect();
    let id = top.get(which % top.len().max(1)).copied();
    let before = id.and_then(|id| pin_of(doc, id));
    let applied = match (edit, id) {
        (Edit::Move, Some(id)) => {
