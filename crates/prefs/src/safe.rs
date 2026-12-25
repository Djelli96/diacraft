//! Text from a client, a file or a program, made safe to put in a sentence a person reads.
//!
//! The one rule of the workspace: the engine's `shown` is this function too (this crate is below the engine). A note names a section, a path or a file name that a hostile file
//! chose, and ids, keys and method names come from the control channel and MCP, which are just as hostile: none of that may reach a status bar or a terminal as it is.

/// Whether `ch` must not reach a message, a log line, a status bar or a terminal as it is: a control character
/// (a newline, an escape that clears a terminal, NUL, DEL, the C1 range); a line or paragraph separator (U+2028 and
/// U+2029, which are not control characters but end a line all the same, so client text could fake one); or one
/// that changes the direction text runs in and so can make it read as something else (the Arabic letter mark, the
/// left-to-right and right-to-left marks, the embeddings and overrides, the isolates).
fn is_dangerous(ch: char) -> bool {
    ch.is_control()
        || matches!(ch, '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{2028}' | '\u{2029}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

/// How `ch` is written when it is dangerous: `\n`, `\r`, `\t`, `\0`, else `\u{1b}` (lower-case hexadecimal).
fn escape(ch: char) -> String {
    match ch {
        '\n' => "\\n".to_owned(),
        '\r' => "\\r".to_owned(),
        '\t' => "\\t".to_owned(),
        '\0' => "\\0".to_owned(),
        other => format!("\\u{{{:x}}}", u32::from(other)),
    }
}

/// `text` for a sentence: dangerous characters escaped, cut at `most` characters of the escaped text with `…`. A very long text costs only the characters shown.
pub(crate) fn shown(text: &str, most: usize) -> String {
    shown_chars(text.chars(), most)
}

/// The characters of a text written for a sentence: dangerous ones escaped (see above), every other one as it is, cut at `most` characters of the escaped text with `…` when there
/// was more. An escape is kept whole or dropped whole, and no character is asked for after the first one that does not fit, so a very long text costs only the characters shown.
pub fn shown_chars(chars: impl IntoIterator<Item = char>, most: usize) -> String {
    let mut out = String::new();
    let mut width = 0_usize;
    for ch in chars {
        let piece = if is_dangerous(ch) { escape(ch) } else { ch.to_string() };
        let len = piece.chars().count();
        if width.saturating_add(len) > most {
            out.push('…');
            break;
        }
        out.push_str(&piece);
        width += len;
    }
    out
}
