//! Text from a client, made safe to show.

/// `text` for a message, a log line or a window: control, line-separator and direction characters escaped, every
/// other character as it is (an apostrophe, a backslash, an accent made of a combining mark, the joiner in an emoji,
/// other scripts), cut at `most` characters of the escaped text with `…` when there was more.
///
/// Ids, keys, paths and method names come from the control channel and MCP, which are hostile, so what they hold
/// never reaches an error as it is. An escape is kept whole or dropped whole, never cut, and a very long text
/// costs only the characters that are shown. A backslash is not escaped, so `\n` in the output can be a newline
/// that was there or the two characters that were. The rule itself is [`diacraft_prefs::shown_chars`], which the
/// settings crate below the engine uses for its own notes.
pub fn shown(text: &str, most: usize) -> String {
    diacraft_prefs::shown_chars(text.chars().inspect(|_| crate::tally::core::text_walked()), most)
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/engine/src/text/tests.rs"]
mod tests;
