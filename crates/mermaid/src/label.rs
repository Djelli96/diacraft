//! Labels: how the text of a node, a link or a subgraph is written, and the text it shows.

mod markdown;

use std::borrow::Cow;

use diacraft_container::entity::decode_reference;
use diacraft_container::text::turns_text_round;

use crate::cursor::Cursor;
use crate::error::Refusal;
use crate::limits::{MAX_ENTITY_BYTES, MAX_LABEL_CHARS};
struct Lines {
    left: usize,
    is_cut: bool,
}
    fn put(&mut self, c: char) {
    fn trim(&mut self) {
    fn finish(mut self) -> String {

/// An entity code: the character it is, `None` for a name that is not read, and how many bytes it is long.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Entity {
    shown: Option<char>,
    length: usize,
}

/// The entity code at byte `at` of `raw`: a `#`, a decimal number or a name, and a `;`. `None` for another `#`.
fn entity(raw: &str, at: usize) -> Option<Entity> {
    let code = raw.get(at..)?;
    let after = code.strip_prefix('#')?;
    let body = after.bytes().take(MAX_ENTITY_BYTES).take_while(|byte| byte.is_ascii_alphanumeric() || *byte == b'_').count();
    if body == 0 || after.as_bytes().get(body) != Some(&b';') {
        return None;
    }
    let name = after.get(..body)?;
    let is_number = name.bytes().all(|byte| byte.is_ascii_digit());
    // A number's `#` is part of what the shared decoder reads.
    let shown = decode_reference(if is_number { code.get(..body.saturating_add(1))? } else { name });
    Some(Entity { shown, length: body.saturating_add(2) })
}

}

#[cfg(test)]
mod tests;
