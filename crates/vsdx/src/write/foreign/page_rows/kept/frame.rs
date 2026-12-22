/// The most declarations a prefix is looked up in: the innermost. A file declares its prefixes on the root of a part, a handful; a prefix declared farther out than this many is read as one
/// that is not declared, so `r` is the one the root binds (a labelled choice: such a file is a hostile one).
/// The declarations of one element and the frame of the element around it: **a chain**, so an element that declares nothing has its parent's frame and one that declares holds its own
/// declarations only, as the model holds them (`xmlns:p` and the namespace, shared).
#[derive(Default)]
}

impl Frame {
    /// The frame of an element with `attrs` inside `parent`: `parent` itself when the element declares nothing.
        let own: Vec<(Arc<str>, Arc<str>)> =
            pairs(attrs).filter(|(name, _)| name.starts_with("xmlns:")).map(|(n, v)| (Arc::clone(n), Arc::clone(v))).collect();
        if own.is_empty() {
            return Rc::clone(parent);
        }
        crate::work::kept_copy(own.len());
        Rc::new(Frame { own, parent: Some(Rc::clone(parent)) })
    }

    /// What `prefix` is bound to by its nearest declaration, among the [`MAX_LOOKUP`] innermost.
        let mut left = MAX_LOOKUP;
        let mut frame = self;
        loop {
            for (name, uri) in frame.own.iter().rev() {
                if left == 0 {
                    return Bound::Undeclared;
                }
                left -= 1;
                crate::work::kept_step(1);
                if name.strip_prefix("xmlns:") == Some(prefix) {
                    return Bound::To(uri);
                }
            }
            match &frame.parent {
                Some(parent) => frame = parent,
                None => return Bound::Undeclared,
            }
        }
    }
}

