//! The engine's words as the window says them: a capital letter first and, for a sentence, a full stop at the end.

/// `words` with its first letter a capital.
pub(crate) fn capitalised(words: &str) -> String {
    let mut chars = words.chars();
    chars.next().map_or_else(String::new, |first| first.to_uppercase().chain(chars).collect())
}

/// `words` as a sentence: without the blanks round it, a capital letter first and a full stop at the end.
pub(crate) fn sentence(words: &str) -> String {
    let text = capitalised(words.trim());
    if text.ends_with('.') { text } else { format!("{text}.") }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/window/sentence/tests.rs"]
mod tests;
