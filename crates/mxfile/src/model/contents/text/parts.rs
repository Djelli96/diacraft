
/// The text's parts as they are made: characters are kept in a buffer that a marker or a field closes, so that the line feed that ends a paragraph is in the characters before it.
#[derive(Default)]
        self.buf.push_str(s);
    }

    fn flush(&mut self) {
        if !self.buf.is_empty() {
            let text = std::mem::take(&mut self.buf);
            self.list.push(TextPart::Chars(Arc::from(text.as_str())));
        }
    }

        self.flush();
        self.list.push(TextPart::Fld { ix, text: Arc::from(shown) });
    }

