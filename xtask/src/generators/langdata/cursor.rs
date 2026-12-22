}

impl<'a> Cursor<'a> {
    fn line(&self, at: usize) -> usize {
        self.text.get(..at).map_or(1, |before| before.bytes().filter(|&b| b == b'\n').count() + 1)
    }

        format!("locmap.cpp: line {}: {what}", self.line(at))
    }

    fn rest(&self) -> &'a str {
        self.text.get(self.at..).unwrap_or("")
    }

    fn skip_space(&mut self) {
        self.at += self.rest().len() - self.rest().trim_start().len();
    }

        if self.peek() == Some(wanted) {
            self.at += wanted.len_utf8();
            Ok(())
        } else {
            Err(self.fail(self.at, &format!("expected `{wanted}` {context}")))
        }
    }

    /// Reads up to (not including) `stop`, at most `cap` bytes.
        self.skip_space();
        let rest = self.rest();
        let end = rest.find(stop).filter(|&end| end <= cap).ok_or_else(|| self.fail(self.at, &format!("expected `{stop}` {context}")))?;
        let token = rest.get(..end).unwrap_or("");
        self.at += end;
        Ok(token)
    }
}

