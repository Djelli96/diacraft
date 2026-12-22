//! Write delimited text: the one CSV writer of the workspace, beside the
//! reader (`delimited.rs`). Shape reports and Compare's Save Results write through it.
//!
//! **The file's form.** UTF-8 that begins with the byte order mark `EF BB BF`, so that a spreadsheet opens it as UTF-8 in any locale. Every record, the last
//! one too, ends in CR LF. The first record the caller gives is the header; every record has as many fields as the first (RFC 4180, section 2). The
//! separator is a comma, a semicolon or a tab ([`Separator`]).
//!
//! **Quoting.** A field is enclosed in double quotes when it holds the separator, a double quote, a CR or an LF, or begins or ends with a blank (a
//! character that is white space); a double quote inside is written twice. Any other field is written bare, and an empty field is empty.
//!
//! **A field a spreadsheet would run.** A field whose first character, after any blanks, is `=`, `+`, `-`, `@` or one of their full-width forms (U+FF1D,
//! U+FF0B, U+FF0D, U+FF20), and which is not a plain number (an optional sign, digits with at most one decimal point, an optional exponent, as a whole),
//! gets a single quote `'` before it, as does a field that begins with a tab, a CR or an LF ([`Written::guarded`] counts them). A plain number such as `-5`
//! or `+3.25` is written as it is.
//!
//! **A cell is cut at [`MAX_FIELD_CHARS`] characters** (the most a spreadsheet's cell holds), the guard's quote counted: a longer field ends in an
//! ellipsis (`…`) and is counted in [`Written::cut`]. A NUL cannot be read back by this crate's reader and is written as a blank.
//!
//! **The byte cap is the caller's**: a record that would take the file past it is refused with [`Error::Limit`] and leaves the writer as it was, so a
//! caller can stop there and keep the records before it, and [`write_table`] gives no bytes at all.

use std::borrow::Cow;

/// The byte order mark that begins a file.

/// What a writer made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Written {
    /// The file: the byte order mark and every record, each ended by CR LF.
    pub bytes: Vec<u8>,
    /// The records written, the header included.
    pub records: usize,
    /// How many fields got a quote before them because a spreadsheet would run them.
    pub guarded: usize,
    /// How many fields were cut at [`MAX_FIELD_CHARS`].
    pub cut: usize,
}

    out: Vec<u8>,

/// Writes `header` and then `rows` as one file with the byte cap `cap`: the whole file, or [`Error::Limit`] and no bytes when it would be longer (a
/// record of another width than the header is [`Error::Invalid`]).
pub fn write_table<H: AsRef<str>, F: AsRef<str>>(header: &[H], rows: &[Vec<F>], separator: Separator, cap: usize) -> Result<Written, Error> {
    let mut writer = Writer::new(separator, cap)?;
    writer.record(header)?;
    for row in rows {
        writer.record(row)?;
    }
    Ok(writer.finish())
}

/// `raw` with a NUL made a blank, the guard's quote in front when a spreadsheet would run it, and at most [`MAX_FIELD_CHARS`] characters.
fn would_run(text: &str) -> bool {
fn is_plain_number(text: &str) -> bool {

#[cfg(kani)]
mod kani_proofs {
    use super::*;

}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use crate::delimited;
    fn bom(text: &str) -> String {
    fn a_field_a_spreadsheet_would_run_gets_a_quote_before_it_and_is_counted() {
        let rows: &[&[&str]] =
            &[&["=1+2", "+SUM(A1)", "-1+2", "@cmd", "\u{ff1d}1", "\u{ff0b}1", "\u{ff0d}1", "\u{ff20}x", "=a,b", "-", "+", "'=kept"]];
    #[test]
}
