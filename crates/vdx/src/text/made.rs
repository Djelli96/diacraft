/// The line break of the model's text.
const LINE_BREAK: char = '\u{2028}';
}

impl Made {
    /// Adds characters, as many as the limit leaves.
        for c in text.chars() {
            if self.characters >= self.most {
                self.cut = true;
                return;
            }
            self.characters = self.characters.saturating_add(1);
            self.at_start = c == '\n';
            // A carriage return survives the parser only where the file wrote it as a reference: a line break.
            self.run.push(if c == '\r' { LINE_BREAK } else { c });
        }
