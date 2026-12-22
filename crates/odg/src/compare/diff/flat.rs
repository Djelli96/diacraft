/// A tree's elements in document order, each with its digest and the number of elements in it (itself included), so that the first child
/// of the element at `i` is at `i + 1` and each next one is after the last one's elements.
        self.digest.get(i).copied().unwrap_or_default()
    }

    /// The label of the element at `i`.
        self.labels.get(i).copied().unwrap_or(vocab::UNLISTED)
    }

    /// The label of the `j`-th attribute of the element at `i`.
        self.attr_start.get(i).and_then(|start| start.checked_add(j)).and_then(|at| self.attr_labels.get(at)).copied().unwrap_or(vocab::UNLISTED)
    }

    /// The indexes of the child elements of the element at `i`, in order.
        let Some(el) = self.el(i) else { return Vec::new() };
        let mut out = Vec::new();
        let mut child = i + 1;
        for node in &el.children {
            if let Node::El(_) = node {
                out.push(child);
                child = child.saturating_add(self.size.get(child).copied().unwrap_or(1));
            }
        }
        out
    }
}

