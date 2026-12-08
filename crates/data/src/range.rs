use crate::{Error, MAX_CELLS, MAX_COLUMNS, MAX_ROWS};

/// One-based locations as recorded in the workbook.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Address {
    pub row: usize,
    pub col: usize,
}

impl Address {
    pub fn parse(s: &str) -> Option<Self> {
        let mut letters = s.strip_prefix('$').unwrap_or(s);
        let end = letters.bytes().position(|b| !b.is_ascii_alphabetic())?;
        let row = letters.get(end..)?;
        let row = row.strip_prefix('$').unwrap_or(row);
        if row.is_empty() || !row.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let row: usize = row.parse().ok()?;
        letters = letters.get(..end)?;
        let col = letters.bytes().try_fold(0usize, |n, b| n.checked_mul(26)?.checked_add(usize::from(b.to_ascii_uppercase() - b'A' + 1)))?;
        ((1..=1_048_576).contains(&row) && (1..=16_384).contains(&col)).then_some(Self { row, col })
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Area {
    pub first: Address,
    pub last: Address,
}

impl Area {
    pub fn dimensions(self) -> Result<(usize, usize), Error> {
        let height = self.last.row.checked_sub(self.first.row).ok_or(Error::Invalid("reversed range"))? + 1;
        let width = self.last.col.checked_sub(self.first.col).ok_or(Error::Invalid("reversed range"))? + 1;
        if height > MAX_ROWS || width > MAX_COLUMNS || height.saturating_mul(width) > MAX_CELLS {
            return Err(Error::Limit("table dimensions"));
        }
        Ok((height, width))
    }

    pub fn contains(self, a: Address) -> bool {
        (self.first.row..=self.last.row).contains(&a.row) && (self.first.col..=self.last.col).contains(&a.col)
    }

    pub fn extend(&mut self, a: Address) {
        self.first.row = self.first.row.min(a.row);
        self.first.col = self.first.col.min(a.col);
        self.last.row = self.last.row.max(a.row);
        self.last.col = self.last.col.max(a.col);
    }
}

/// Only a static, local rectangle can be selected. Expressions, unions and external references
/// are never evaluated. Quoted worksheet names escape an apostrophe by doubling it.
pub(crate) fn named_area(text: &str) -> Option<(String, Area)> {
    let (sheet, cells) = text.trim().rsplit_once('!')?;
    let name = if let Some(quoted) = sheet.strip_prefix('\'') { quoted.strip_suffix('\'')?.replace("''", "'") } else { sheet.to_owned() };
    if name.contains(['[', ']']) {
        return None;
    }
    let (first, last) = cells.split_once(':').unwrap_or((cells, cells));
    let area = Area { first: Address::parse(first)?, last: Address::parse(last)? };
    Some((name, area))
}
