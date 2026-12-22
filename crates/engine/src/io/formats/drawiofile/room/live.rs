use diacraft_sheetxml::model::{Released, grown, held_bytes_of};

        if self.model > model_limit && !self.exact {
            self.model = held_bytes_of(self.snapshots.iter().chain([&self.current]), u64::MAX);
            self.exact = true;
        }
        (self.model <= model_limit).then_some(scratch)
    }

    /// Follow the changed chunks. The fast path never walks the unchanged parts of a large drawing for each page or each route.
        let old = std::mem::replace(&mut self.current, doc.clone());
        let added = grown(&old, doc, u64::MAX).bytes;
        let freed = Released::new().release(&old).bytes;
        drop(old);
        self.model = self.model.saturating_sub(freed).saturating_add(added);
        self.exact &= added == 0 && freed == 0;
        if self.admitted_scratch(0).is_none() {
            self.refused = true;
        }
    }
}

/// A model change precedes another evaluation. Outside an import this does no accounting.
pub(crate) fn observe(doc: &Document) -> Result<(), Problem> {
    CURRENT.with_borrow(|room| {
        if let Some(room) = room {
            let mut live = room.lock();
            live.observe(doc);
            if live.refused {
                return Err(Problem::failed("there is not enough memory to finish the drawing"));
            }
        }
        Ok(())
    })
}

