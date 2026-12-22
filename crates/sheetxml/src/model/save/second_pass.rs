    let mut check = Check::begin(&document, blobs, &mut budget, &mut notes)?;
    let (pages, masters) = (check.lists().pages.clone(), check.lists().masters.clone());
    let document_bytes = diacraft_container::xml::to_bytes(&document, &[], &[], true)?;
    drop(document);
    emit(SavedOwned { role: PartRole::Document, name: "", bytes: document_bytes, lists: Some(check.lists()) })?;
    let mut sink = NoSink;
    let mut again = Encoder::resume(&mut sink, state);
    again.set_byte_cap(part_bytes, part_error.0, part_error.1);
    for (at, (page, (id, name))) in doc.pages.iter().zip(&pages).enumerate() {
        let bytes = match kept.get_mut(at).and_then(Option::take) {
            Some(held) => held,
            None => {
                let mut out = ByteSink::new(part_bytes, part_error);
                again.page_stream(page, Some(child), &mut out)?;
                out.finish()?
            }
        };
        check.page_bytes(&bytes, *id)?;
        emit(SavedOwned { role: PartRole::Page { id: *id }, name, bytes, lists: None })?;
    }
    for (at, (master, (id, name))) in doc.masters.iter().zip(&masters).enumerate() {
        let bytes = match kept.get_mut(doc.pages.len().saturating_add(at)).and_then(Option::take) {
            Some(held) => held,
            None => {
                let mut out = ByteSink::new(part_bytes, part_error);
                again.master_stream(master, Some(child), &mut out)?;
                out.finish()?
            }
        };
        check.master_bytes(&bytes, *id)?;
        emit(SavedOwned { role: PartRole::Master { id: *id }, name, bytes, lists: None })?;
    }
    check.finish()
