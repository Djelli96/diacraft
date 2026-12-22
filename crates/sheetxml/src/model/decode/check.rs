    /// open holds it: a check that did not would pass a drawing the open refuses.
    held_back: u64,
}

impl<'b> Check<'b> {
    /// Begins the check with the document part, which is read, charged and let go.
        document: &El,
        blobs: &'b dyn BlobSource,
        budget: &'b mut Budget,
        notes: &'b mut Vec<DecodeNote>,
    ) -> Result<Check<'b>, CodecError> {
        let lists = part_lists(document)?;
        let mut dec = Dec::new(budget, notes, blobs).sharing(Sharing::Count);
        dec.records = Some(PartContext::new(&lists).records);
        dec.begin_part("document");
        let sc = part_scope(&mut dec, document, el::DOCUMENT, "document")?;
        drop(dec.document(document, &sc)?);
        Ok(Check { dec, lists, held_back })
    }

    /// What the document part lists.
        &self.lists
    }

    /// Reads and lets go the page part `tree`, which is the page whose `ID` is `id`.
        self.dec.read_page(tree, id).map(drop)
    }

    /// Reads and lets go the master part `tree`.
        self.dec.read_master(tree, id).map(drop)
    }

    /// Reads and lets go the page part whose bytes are `bytes`, as a stream of the children of its root (what an open does of a source that holds the part as bytes).
        self.dec.read_page_bytes(bytes, id).map(drop)
    }

    /// Reads and lets go the master part whose bytes are `bytes`.
        self.dec.read_master_bytes(bytes, id).map(drop)
    }

    /// Ends the check: what was lost, counted, is one more item.
        self.dec.budget.release_tree(self.held_back);
        finish(self.dec)
    }
}
