
impl FirstPass<'_> {
    /// Part `at` of `doc` (the pages and then the masters) made as a stream by `enc` into a sink of `cap` bytes.
        let mut sink = ByteSink::new(cap, self.part_error);
        let items = match self.doc.pages.get(at) {
            Some(page) => enc.page_stream(page, Some(child), &mut sink)?,
            None => match self.doc.masters.get(at - self.doc.pages.len()) {
                Some(master) => enc.master_stream(master, Some(child), &mut sink)?,
                None => return Err(CodecError::malformed("document", "a part the save has no model for")),
            },
        };
        Ok((items, sink.finish()))
    }

    /// The same, as a task that makes it with an encoder of its own: **it meets no blob it could number** (the numbers are given in the order the parts use them, and a part made out of order
    /// cannot know them), and a part that does, or passes a cap that is the task's share, is an `Err` that the caller makes again in its place.
        let mut none = NoSink;
        let mut enc = Encoder::new(&mut none);
        enc.set_cap(self.caps.0, "XML items in one part", self.caps.0);
        enc.set_byte_cap(self.caps.1, self.part_error.0, self.part_error.1);
        self.make(&mut enc, at, cap, child)
    }
        over(total)?;
        let parts = doc.pages.len().saturating_add(doc.masters.len());
        kept.try_reserve_exact(parts).map_err(|_| limit("parts in the drawing", u64::MAX))?;
        let mut kept_bytes = 0u64;
            let (items, finished) = made?;
            total = total.saturating_add(items);
            over(total)?;
            let part = finished?;
            let len = u64::try_from(part.len()).unwrap_or(u64::MAX);
            bytes = bytes.saturating_add(len);
            if kept_bytes.saturating_add(len) <= par.keep / 2 {
                kept_bytes += len;
                kept.push(Some(part));
            } else {
                kept.push(None);
            }
            Ok(())
        };
        let window = usize::try_from(par.keep / 2).unwrap_or(usize::MAX);
        let together = par.threads > 1 && window > 0 && parts > 1;
        if together {
            // The share of a child's tree that a part made beside others has: the trees of the parts in flight are together what one tree is.
            let expected = |at: usize| -> usize {
                let shapes =
                    doc.pages.get(at).map(|p| p.shapes.len()).or_else(|| doc.masters.get(at - doc.pages.len()).map(|m| m.shapes.len())).unwrap_or(0);
                usize::try_from(expected_bytes(shapes)).unwrap_or(usize::MAX)
            };
            let speculative = |at: usize| expected(at) <= window;
            diacraft_container::par::lane(par.threads, |lane: &Lane<'_, '_, Made>| -> Result<(), CodecError> {
                // The part `next` is the next one to take into the totals: its result from the lane if it was given to a thread, and made here otherwise.
                let mut next = 0usize;
                let mut commit = |lane: &Lane<'_, '_, Made>, at: usize| -> Result<(), CodecError> {
                    let made = match speculative(at).then(|| lane.take()).flatten() {
                        // A part that fits its share, meets no blob and is not refused is the single-threaded part; any other is made as a single thread makes it, here and now.
                        Some(Ok(done @ Ok((_, Ok(_))))) => done,
                    };
                    take(made, &mut kept)
                };
                for at in 0..parts {
                    if speculative(at) {
                        let charge = expected(at);
                        while lane.pending() > 0 && lane.charged().saturating_add(charge) > window {
                            commit(lane, next)?;
                            next += 1;
                        }
                        let cap = u64::try_from(charge).unwrap_or(u64::MAX).min(part_bytes);
                        lane.submit(charge, move || first.alone(at, cap, share));
                    }
                }
                while next < parts {
                    commit(lane, next)?;
                    next += 1;
                }
                Ok(())
            })?;
        } else {
            for at in 0..parts {
    let mut enc = Encoder::new(blobs);
    enc.check_document(doc)?;
    // The document part is a tree, held to what the reader takes in one.
    let (mut document, doc_items) = enc.document_part(doc)?;
    let doc_bytes = enc.part_bytes();
    // A child has the room that is left beside the model and the document part's tree, which is held while the pages and masters are made.
    enc.add_blob_list(&mut document, doc_items, doc_bytes)?;
    enc.finish_document(&mut document, doc)?;
    let sizes: Vec<u64> = enc.records().iter().map(|r| r.size).collect();
    let count = 1usize.saturating_add(doc.pages.len()).saturating_add(doc.masters.len());
