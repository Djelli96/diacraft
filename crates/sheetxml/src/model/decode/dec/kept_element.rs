use std::sync::Arc;

use diacraft_container::xml::{El, Node};
        used.insert(e.name.split_once(':').map_or(String::new(), |(p, _)| p.to_owned()));
        let mut attrs = RawAttrs::new();
        for (k, v) in &e.attrs {
            if attr_written_len(v) > ATTR_WRITTEN_MAX {
                return Err(limit("bytes of an unknown attribute as written", ATTR_WRITTEN_MAX));
            }
            if k != "xmlns"
                && !k.starts_with("xmlns:")
                && let Some((p, _)) = k.split_once(':')
                && p != "xml"
            {
                used.insert(p.to_owned());
            }
        struct Frame<'a> {
            name: String,
            attrs: RawAttrs,
            children: Vec<RawNode>,
            /// The characters read since the last node that is kept: text and CDATA, and what a dropped comment or instruction leaves between them, are one run,
            /// as a parse of what is written gives them back (two texts side by side are one when the part is read again). Made a node when another node comes.
            text: String,
            rest: std::slice::Iter<'a, Node>,
        }
        impl Frame<'_> {
            fn flush(&mut self) {
                if !self.text.is_empty() {
                    let run = std::mem::take(&mut self.text);
                    self.children.push(RawNode::Text(Arc::from(run.as_str())));
                }
            }
        }
            let step = match stack.last_mut() {
                None => return Err(self.bad("an unknown element with no frame")),
                Some(top) => top.rest.next(),
            };
            match step {
                Some(Node::El(c)) => {
                    if stack.len() >= MAX_KEPT_DEPTH {
                        return Err(CodecError::Limit { what: "levels of a kept element", max: u64::try_from(MAX_KEPT_DEPTH).unwrap_or(u64::MAX) });
                    }
                    if let Some(top) = stack.last_mut() {
                        top.flush();
                    }
                    stack.push(Frame { name, attrs, children: Vec::new(), text: String::new(), rest: c.children.iter() });
                }
                Some(Node::Text(t) | Node::CData(t)) => {
                    self.budget.charge_items(1)?;
                    self.budget.charge_bytes(UNKNOWN_TEXT_BYTES.saturating_add(text_bytes(t.len())))?;
                    if let Some(top) = stack.last_mut() {
                        top.text.push_str(t);
                    }
                }
                Some(Node::Comment(c)) => {
                    self.budget.charge_items(1)?;
                    if !comment_writable(c) {
                        // The reader took what the writer cannot write: kept, the drawing would open and could not be saved. It is counted as lost.
                        self.saw_unknown();
                        continue;
                    }
                    self.budget.charge_bytes(UNKNOWN_COMMENT_BYTES.saturating_add(text_bytes(c.len())))?;
                    if let Some(top) = stack.last_mut() {
                        top.flush();
                        top.children.push(RawNode::Comment(Self::arc(c)));
                    }
                }
                Some(Node::Pi { target, data }) => {
                    self.budget.charge_items(1)?;
                    if !pi_writable(target, data) {
                        // An instruction with no target (`<??>`) or a target that is no name (`<?1a d?>`): the reader takes it and the writer cannot write it. It is
                        // counted as lost, and the drawing saves.
                        self.saw_unknown();
                        continue;
                    }
                    self.budget.charge_bytes(UNKNOWN_PI_BYTES.saturating_add(text_bytes(target.len().saturating_add(data.len()))))?;
                    if let Some(top) = stack.last_mut() {
                        top.flush();
                        top.children.push(RawNode::Pi { target: Self::arc(target), data: Self::arc(data) });
                    }
                }
                None => {
                    let Some(mut done) = stack.pop() else { return Err(self.bad("an unknown element with no frame")) };
                    done.flush();
                    let raw = RawElement { name: Arc::from(done.name.as_str()), attrs: done.attrs, children: done.children };
                    match stack.last_mut() {
                        Some(parent) => parent.children.push(RawNode::Element(raw)),
        let own: HashSet<&str> = root.attrs.iter().map(|(k, _)| k.as_str()).collect();
        let mut declarations: Vec<(String, String)> = Vec::new();
            let key = if prefix.is_empty() { "xmlns".to_owned() } else { format!("xmlns:{prefix}") };
            if own.contains(key.as_str()) {
                continue;
            }
            if let Some(uri) = sc.bound(prefix) {
                // Copied from the scope as the reader read it, and written as the writer spells it (a quote is six bytes): held to the reader's cap as written.
                if attr_written_len(&uri) > ATTR_WRITTEN_MAX {
                    return Err(limit("bytes of an unknown attribute as written", ATTR_WRITTEN_MAX));
                }
                self.budget.charge_text(uri.len())?;
                declarations.push((key, uri));
            }
        }
