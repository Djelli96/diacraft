    nodes: std::iter::Peekable<std::vec::IntoIter<(u32, &'k RawNode)>>,
    elements: u32,
}

impl<'k> Interleave<'k> {
        let mut nodes: Vec<(u32, &RawNode)> = native
            .map(|k| {
                k.kept
                    .iter()
                    .map(|p| (p.after, &p.node))
                    .collect()
            })
            .unwrap_or_default();
        nodes.shared_sort_by_key(|(after, _)| *after);
        Interleave { nodes: nodes.into_iter().peekable(), elements: 0 }
    }

    /// Gives `node` to the sink, after the unknown nodes that belong before it. **Each unknown node is a child of its own** (`cap`): its items are counted against the cap of a
    /// child and added to the part's, as those of every other child are, and not against the part's as a whole.
        if matches!(node, Node::El(_)) {
            while let Some((_, n)) = self.nodes.next_if(|(after, _)| *after <= self.elements) {
                let literal = enc.one_child(cap, |enc| enc.literal(n))?;
                sink.child(literal)?;
            }
            self.elements = self.elements.saturating_add(1);
        }
        sink.child(node)
    }

    /// The unknown nodes that followed more known elements than the part has.
        for (_, n) in self.nodes {
            let literal = enc.one_child(cap, |enc| enc.literal(n))?;
            sink.child(literal)?;
        }
        Ok(())
    }
}

