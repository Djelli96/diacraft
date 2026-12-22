        if !in_prolog || self.prolog_content {
            return Err(malformed(offset, "an XML declaration that is not at the start"));
        }
        self.prolog_content = true;
        match decl.version() {
            Ok(v) if v == "1.0" => {}
            _ => return Err(malformed(offset, "an XML version other than 1.0")),
        }
        if let Some(declared) = decl.encoding() {
            let declared = declared.map_err(|e| malformed(offset, e.to_string()))?.into_owned();
            if !encoding_matches(&declared, self.encoding) && !self.read_as_us_ascii(&declared) {
                return Err(malformed(
                    offset,
                    format!("the declared encoding {declared:?} is not the encoding of the bytes, or is not UTF-8 or UTF-16"),
                ));
            }
        }
        }
        check_chars(&content, offset)?;
        self.doctype_seen = true;
        self.prolog_content = true;
            Event::Text(t) => {
                // The text as written: no line-end normalisation here, `line_ends` below is the one place that does it.
                let s = t.into_inner();
                check_chars(&s, offset)?;
                // XML 1.0 section 2.4: `]]>` may not appear in character data (`]]&gt;` may).
                if s.contains("]]>") {
                    return Err(malformed(offset, "`]]>` in character data"));
                }
                self.text(line_ends(&s), offset, false)?;
            }
            Event::GeneralRef(r) => {
                let body = r.into_inner();
                let s = resolve_reference(&body, offset)?;
                // A reference is not a literal line break: no `line_ends`, a `&#13;` stays a CR.
                self.text(s, offset, true)?;
            }
            Event::CData(c) => {
                let s = c.into_inner();
                check_chars(&s, offset)?;
                self.leaf(Node::CData(line_ends(&s).into_owned()), offset)?;
            }
            Event::Comment(c) => {
                self.prolog_content |= in_prolog;
                let s = c.into_inner();
                check_chars(&s, offset)?;
                if !self.stack.is_empty() {
                    self.leaf(Node::Comment(line_ends(&s).into_owned()), offset)?;
                }
            }
            Event::PI(pi) => {
                self.prolog_content |= in_prolog;
                let target = pi.target().to_owned();
                if target.eq_ignore_ascii_case("xml") {
                    return Err(malformed(offset, "`xml` is not a processing instruction target"));
                }
                let data = pi.content();
                check_chars(data, offset)?;
                if !self.stack.is_empty() {
                    self.leaf(Node::Pi { target, data: line_ends(data.trim_start()).into_owned() }, offset)?;
                }
            }
