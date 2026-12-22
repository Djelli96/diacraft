}

impl<H: Hasher> Fingerprint<H> {
    /// Hashes a piece of text, and counts its bytes.
        text.hash(&mut self.h);
        self.bytes = self.bytes.saturating_add(text.len());
    }

    /// Hashes a piece of text that may be there, and counts its bytes.
        text.hash(&mut self.h);
        self.bytes = self.bytes.saturating_add(text.map_or(0, str::len));
    }

        for (name, value) in raw.iter() {
            self.text(name);
            self.text(value);
            self.nodes += 1;
        }
    }

    /// The kept elements, text, comments and instructions, in order, each by what it holds: iterative, and counted.
        let mut work: Vec<&RawNode> = Vec::new();
        for placed in kept.iter() {
            placed.after.hash(&mut self.h);
            work.push(&placed.node);
            while let Some(node) = work.pop() {
                self.nodes += 1;
                match node {
                    RawNode::Element(element) => {
                        0_u8.hash(&mut self.h);
                        self.text(&element.name);
                        self.attrs(&element.attrs);
                        element.children.len().hash(&mut self.h);
                        work.extend(element.children.iter().rev());
                    }
                    RawNode::Text(text) => {
                        1_u8.hash(&mut self.h);
                        self.text(text);
                    }
                    RawNode::Comment(text) => {
                        2_u8.hash(&mut self.h);
                        self.text(text);
                    }
                    RawNode::Pi { target, data } => {
                        3_u8.hash(&mut self.h);
                        self.text(target);
                        self.text(data);
                    }
                }
            }
        }
    }

        self.text(name);
        self.maybe(cell.formula.text());
        self.maybe(cell.value.as_ref().map(Value::text));
        self.maybe(cell.unit.as_deref());
        self.maybe(cell.error.as_deref());
        self.attrs(&cell.raw);
        if let Some(extra) = &cell.extra {
            self.maybe(extra.text.as_deref());
            self.kept(&extra.passthrough);
        }
        self.nodes += 1;
    }
}

