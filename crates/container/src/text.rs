//! Characters a label leaves out because they could make it read as another: the embeddings, overrides and isolates that turn text round, and the noncharacters
//! U+FFFE and U+FFFF that no drawing's file can hold.

/// Whether `c` turns the text after it round (U+202A to U+202E, U+2066 to U+2069) or is one of the noncharacters U+FFFE and U+FFFF.
pub fn turns_text_round(c: char) -> bool {
    matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{fffe}' | '\u{ffff}')
}

#[cfg(test)]
mod tests;
