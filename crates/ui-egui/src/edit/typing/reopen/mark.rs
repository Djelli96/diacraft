
/// The state of the drawing just after a step, which tells that step from any other.
    depth: usize,
    label: String,
    pages: Vec<Weak<Page>>,
}

impl Mark {
    /// The mark of the drawing as it is now; `None` with no drawing, or no step to take back.
        let history = session.history()?;
        let pages = session.document()?.pages.iter().map(Arc::downgrade).collect();
        Some(Mark { depth: history.undo_len(), label: history.next_undo_label()?.to_owned(), pages })
    }

        self.depth == other.depth
            && self.label == other.label
            && self.pages.len() == other.pages.len()
            && self.pages.iter().zip(&other.pages).all(|(a, b)| a.ptr_eq(b))
    }
}

