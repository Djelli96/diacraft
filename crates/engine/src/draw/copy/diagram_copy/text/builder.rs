        self.rows.get_or_insert(rows);
        self.segments.push(Segment { cp, piece });
    }

    /// Characters: a line feed ends a paragraph, `\r\n` and `\r` read as one.
        let text = chars.replace("\r\n", "\n").replace('\r', "\n");
        for (n, piece) in text.split('\n').enumerate() {
            if n > 0 {
                self.end(rows);
            }
            if !piece.is_empty() {
                self.push(cp, rows, Piece::Text(piece.to_owned()));
            }
        }
    }

    fn end(&mut self, rows: (u32, u32)) {
        let (pp, tp) = self.rows.take().unwrap_or(rows);
        self.lines.push(Line { pp, tp, segments: std::mem::take(&mut self.segments) });
    }

