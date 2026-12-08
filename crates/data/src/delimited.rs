use std::borrow::Cow;

use crate::{Cell, Error, MAX_CELL_BYTES, MAX_CELLS, MAX_COLUMNS, MAX_ROWS, MAX_TABLE_TEXT_BYTES};

fn decode(bytes: &[u8]) -> Result<Cow<'_, str>, Error> {
    let little = bytes.starts_with(&[0xff, 0xfe]);
    if !little && !bytes.starts_with(&[0xfe, 0xff]) {
        return std::str::from_utf8(bytes).map(Cow::Borrowed).map_err(|_| Error::Invalid("expected UTF-8 or byte-order-marked UTF-16 text"));
    }
    let (units, remainder) = bytes.get(2..).unwrap_or_default().as_chunks::<2>();
    if !remainder.is_empty() {
        return Err(Error::Invalid("incomplete UTF-16 code unit"));
    }
    let units = units.iter().map(|&pair| if little { u16::from_le_bytes(pair) } else { u16::from_be_bytes(pair) });
    let mut text = String::new();
    for ch in char::decode_utf16(units) {
        let ch = ch.map_err(|_| Error::Invalid("invalid UTF-16 text"))?;
        if text.len() + ch.len_utf8() > MAX_TABLE_TEXT_BYTES {
            return Err(Error::Limit("decoded text bytes"));
        }
        text.push(ch);
    }
    Ok(Cow::Owned(text))
}

/// Delimiters and record ends belong to the field inside quotes.
pub(crate) fn read(bytes: &[u8], delimiter: char) -> Result<Vec<Vec<Cell>>, Error> {
    let text = decode(bytes)?;
    let mut chars = text.strip_prefix('\u{feff}').unwrap_or(&text).chars().peekable();
    let mut records = Records::default();
    let mut field = String::new();
    let mut quoted = false;
    let mut closed = false;
    let mut started = false;
    while let Some(ch) = chars.next() {
        if ch == '\0' {
            return Err(Error::Invalid("NUL in delimited text"));
        }
        if quoted {
            if ch != '"' {
                push(&mut field, ch)?;
            } else if chars.next_if_eq(&'"').is_some() {
                push(&mut field, '"')?;
            } else {
                quoted = false;
                closed = true;
            }
            continue;
        }
        if ch == delimiter || ch == '\n' || ch == '\r' {
            records.field(std::mem::take(&mut field), closed)?;
            closed = false;
            started = ch == delimiter;
            if ch != delimiter {
                if ch == '\r' {
                    chars.next_if_eq(&'\n');
                }
                records.end_row()?;
            }
        } else if closed {
            return Err(Error::Invalid("unexpected text after a closing quote"));
        } else if ch == '"' {
            if !field.is_empty() {
                return Err(Error::Invalid("quote inside an unquoted field"));
            }
            quoted = true;
            started = true;
        } else {
            push(&mut field, ch)?;
            started = true;
        }
    }
    if quoted {
        return Err(Error::Invalid("unterminated quoted field"));
    }
    if started {
        records.field(field, closed)?;
        records.end_row()?;
    }
    if records.rows.is_empty() {
        return Err(Error::Empty);
    }
    Ok(records.rows)
}

fn push(s: &mut String, ch: char) -> Result<(), Error> {
    if s.len() + ch.len_utf8() > MAX_CELL_BYTES {
        return Err(Error::Limit("cell text bytes"));
    }
    s.push(ch);
    Ok(())
}

#[derive(Default)]
struct Records {
    rows: Vec<Vec<Cell>>,
    row: Vec<Cell>,
    count: usize,
}

impl Records {
    fn field(&mut self, text: String, quoted: bool) -> Result<(), Error> {
        if self.row.len() == MAX_COLUMNS {
            return Err(Error::Limit("columns"));
        }
        if self.count == MAX_CELLS {
            return Err(Error::Limit("cells"));
        }
        self.row.push(if text.is_empty() && !quoted { Cell::Blank } else { Cell::Text(text.into()) });
        self.count += 1;
        Ok(())
    }

    fn end_row(&mut self) -> Result<(), Error> {
        if self.rows.len() == MAX_ROWS {
            return Err(Error::Limit("rows"));
        }
        if self.rows.first().is_some_and(|first| self.row.len() != first.len()) {
            return Err(Error::Invalid("inconsistent number of delimited fields"));
        }
        self.rows.push(std::mem::take(&mut self.row));
        Ok(())
    }
}
