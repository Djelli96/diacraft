        if self.book.as_ref().is_some_and(|b| b.remainders.is_none()) {
            self.work.charge_steps(odf.styles.len().saturating_add(1))?;
            for (at, kept) in odf.styles.iter().enumerate() {
                if kept.family.as_ref() == "auto:graphic" {
                    index.entry(kept.name.to_string()).or_insert(at);
                }
            }
            // Where a prefix a style kept is bound when the style does not declare it: the root of `content.xml` and the container of its automatic styles, as the file had them.
            for key in ["content.xml", "content.xml/office:automatic-styles"] {
                if let Some((_, attrs)) = odf.roots.iter().find(|(n, _)| &**n == key) {
                    self.work.charge_steps(attrs.len())?;
                }
            }
            if let Some(book) = self.book.as_mut() {
                book.remainders = Some(index);
                book.remainder_bound = Some(bound);
            }
        }
        let at = self.book.as_ref().and_then(|b| b.remainders.as_ref()).and_then(|m| m.get(name)).copied();
        let el = &kept.element;
        self.work.charge_steps(el.attrs.len().saturating_add(el.children.len()).saturating_add(1))?;
        let scope =
            self.book.as_ref().and_then(|b| b.auto.as_ref()).map(|a| a.scope).ok_or(WriteError::Unsupported("a part with no automatic styles"))?;
        let pfx = Pfx::of(&mut self.scopes, scope, self.work);
        let bound = self.book.as_ref().and_then(|b| b.remainder_bound.clone()).unwrap_or_default();
        let mut seen_graphic = false;
        for child in &el.children {
            let RawNode::Element(props) = child else {
                // A text, a comment or an instruction among the children has no place in the style written, unless it is blank.
                if !matches!(child, RawNode::Text(t) if t.trim().is_empty()) {
                    made.complete = false;
                }
                continue;
            };
            // The paragraph and the text properties are written after the graphic properties in ODF's order, and for each shape when a cell reads an attribute of one.
            let text = holder == Some("text-properties");
            if (text || holder == Some("paragraph-properties")) && !made.rest.properties.iter().any(|kept| kept.text == text) {
                    Some(kept) => made.rest.properties.push(kept),
                    None => made.complete = false,
                }
                Self::bound_rest(&made)?;
                continue;
            }
            if holder != Some("graphic-properties") || seen_graphic {
                // Another properties element, or any other child: written whole after the graphic properties.
                    Some(text) => made.rest.after.push_str(&text),
                    None => made.complete = false,
                }
                Self::bound_rest(&made)?;
                continue;
            }
            seen_graphic = true;
            self.work.charge_steps(props.attrs.len().saturating_add(props.children.len()))?;
                    continue;
                }
                match attr_ns(k) {
                    Some((ns, l)) if !has_bad_char(v) => {
                        // The bytes of the value are charged before they are copied, once for the style (the copy is shared by every shape that names it).
                        self.work.charge_copy(v.len().saturating_add(l.len()), self.limits)?;
                        made.attrs.push((ns, l.to_owned(), v.to_owned()));
                    }
                    Some(_) => made.complete = false,
                }
                Self::bound_rest(&made)?;
            }
            for inner in &props.children {
                match inner {
                        Some(text) => made.rest.graphic_children.push_str(&text),
                        None => made.complete = false,
                    },
                    RawNode::Text(t) if t.trim().is_empty() => {}
                    _ => made.complete = false,
                }
                Self::bound_rest(&made)?;
            }
        }
        made.rest.properties.shared_sort_by_key(|kept| kept.text);
        made.rest.own_bound = own_bound;
