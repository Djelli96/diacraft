//! The delimiter of a text file nobody chose one for, on short ASCII texts.
//!
//! **Not proved here:** texts with characters past ASCII, and longer texts; the unit tests hold them. `read` is out of Kani's reach: with
//! the rows, cells and texts it builds, every ASCII text of four characters ran past 600 s, and so did every one with no quote and no NUL. Its limits (rows,
//! columns, cells, cell bytes) are each checked before the push they guard; the unit tests hold its records.
use super::*;

fn line_end(b: u8) -> bool {
    b == b'\r' || b == b'\n'
}

/// Whether the byte at `i` stands outside quotes: an even number of double quotes come before it.
fn outside_quotes(bytes: &[u8], i: usize) -> bool {
    bytes[..i].iter().filter(|&&b| b == b'"').count() % 2 == 0
}

/// `default_delimiter` for **every** ASCII text of six characters. The first line that holds anything runs from its first character that is no line end to
/// the next line end outside quotes. The delimiter is a semicolon exactly when that line has no comma outside quotes and has a semicolon outside quotes; a tab
/// exactly when it has a tab and neither of those; a comma otherwise.
#[kani::proof]
#[kani::unwind(8)]
fn the_default_delimiter_of_six_characters_is_told_from_the_first_line_that_holds_anything() {
    let bytes: [u8; 6] = kani::any();
    kani::assume(bytes.is_ascii());
    let Ok(text) = core::str::from_utf8(&bytes) else { return };
    let found = default_delimiter(text);
    let (mut comma, mut semicolon, mut tab) = (false, false, false);
    if let Some(start) = bytes.iter().position(|&b| !line_end(b)) {
        let end = (start + 1..bytes.len()).find(|&i| line_end(bytes[i]) && outside_quotes(&bytes, i)).unwrap_or(bytes.len());
        for i in start..end {
            if outside_quotes(&bytes, i) {
                comma |= bytes[i] == b',';
                semicolon |= bytes[i] == b';';
                tab |= bytes[i] == b'\t';
            }
        }
    }
    assert!(matches!(found, ',' | ';' | '\t'));
    assert!((found == ';') == (!comma && semicolon));
    assert!((found == '\t') == (!comma && !semicolon && tab));
    let blank_first = line_end(bytes[0]);
    let any_comma = bytes.iter().any(|&b| b == b',');
    let any_semicolon = bytes.iter().any(|&b| b == b';');
    kani::cover!((found == ';') & blank_first, "a semicolon after a blank line");
    kani::cover!((found == ';') & any_comma, "a semicolon, with a comma inside quotes or on a later line");
    kani::cover!((found == ',') & semicolon, "a comma and a semicolon: the comma");
    kani::cover!((found == ',') & !semicolon & any_semicolon, "a semicolon inside quotes or on a later line: the comma");
    kani::cover!(found == '\t', "a tab");
}
