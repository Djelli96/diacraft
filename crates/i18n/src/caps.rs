//! Holding a catalog to the numbers of [`crate::limits`] before it is used.

use crate::limits::{MAX_CATALOG_BYTES, MAX_ROW_BYTES, MAX_ROWS};

/// The most problems [`cap_catalog`] names; the rest are counted.
const MOST_PROBLEMS: usize = 10;

/// `text` as a catalog of the numbers allow, and what it left out, in words for the log.
///
/// A catalog past [`MAX_CATALOG_BYTES`] is left out whole, a row past [`MAX_ROW_BYTES`] is left out, and the rows after the first [`MAX_ROWS`] are left out. Comment and empty lines
/// are no rows. The work is one pass over the text.
pub fn cap_catalog(text: &str) -> (String, Vec<String>) {
    if text.len() > MAX_CATALOG_BYTES {
        return (
            String::new(),
            vec![format!("the catalog is {} bytes, past the {MAX_CATALOG_BYTES} a catalog may have; it is not used", text.len())],
        );
    }
    let mut kept = String::with_capacity(text.len());
    let mut problems = Vec::new();
    let (mut rows, mut too_long, mut too_many) = (0_usize, 0_usize, 0_usize);
    for (number, line) in text.split('\n').enumerate() {
        let is_row = !line.is_empty() && !line.starts_with('#') && line != "\r";
        if is_row && line.len() > MAX_ROW_BYTES {
            too_long += 1;
            if problems.len() < MOST_PROBLEMS {
                problems.push(format!(
                    "line {}: the row is {} bytes, past the {MAX_ROW_BYTES} a row may have; it is left out",
                    number + 1,
                    line.len()
                ));
            }
            continue;
        }
        if is_row {
            if rows >= MAX_ROWS {
                too_many += 1;
                continue;
            }
            rows += 1;
        }
        kept.push_str(line);
        kept.push('\n');
    }
    if too_many > 0 {
        problems.push(format!("{too_many} rows after the first {MAX_ROWS} are left out"));
    }
    if too_long > MOST_PROBLEMS {
        problems.push(format!("{} more rows past {MAX_ROW_BYTES} bytes are left out", too_long - MOST_PROBLEMS));
    }
    (kept, problems)
}
