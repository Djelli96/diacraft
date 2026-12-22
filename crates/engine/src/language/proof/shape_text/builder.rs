}

impl Builder {
    fn put(&mut self, c: char, language: &Effective) {
        self.text.push(c);
        let at = self.chars;
        self.chars = self.chars.saturating_add(1);
        match self.spans.last_mut() {
            Some(span) if span.range.end == at && span.language == *language => span.range.end = self.chars,
            _ => self.spans.push(Span { range: at..self.chars, language: language.clone() }),
        }
    }

    /// A character of the shape's own text: a line end closes the paragraph.
        if c == '\n' {
            self.editable = self.editable.saturating_add(1);
            self.close();
        } else {
            self.put(c, language);
            self.editable = self.editable.saturating_add(1);
        }
    }

    /// A field: a separator that is no character of the shape's editable text.
        self.fields.push(self.chars);
        self.put(FIELD_SEPARATOR, language);
    }

        if !self.text.is_empty() {
            self.bytes = self.bytes.saturating_add(self.text.len() as u64);
            self.paragraphs.push(Paragraph {
                text: std::mem::take(&mut self.text),
                spans: std::mem::take(&mut self.spans),
                start: self.start,
                fields: std::mem::take(&mut self.fields),
            });
        }
        self.text.clear();
        self.spans.clear();
        self.fields.clear();
        self.chars = 0;
        self.start = self.editable;
    }
}

