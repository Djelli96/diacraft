//! What the Spelling window reads from the engine's answers: the word it stops at with its line of text, the languages not checked, and where the walk goes on.

use serde_json::Value;

/// The most characters shown before and after the word in its line.
const CONTEXT: usize = 30;
/// The most suggestions the window keeps.
const MOST_SUGGESTIONS: usize = 20;
/// The most languages the end of the check names.
const MOST_UNCHECKED: usize = 64;

/// One place the check stops at.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Stop {
    pub page: u32,
    pub id: u32,
    /// Which of the shapes of that `ID` on the page it is, from 0.
    pub nth: u32,
    /// The characters of the shape's text the word covers, as `shape.set_text` counts them.
    pub start: usize,
    pub end: usize,
    pub word: String,
    pub repeated: bool,
    /// The shape's text may not be edited.
    pub locked: bool,
    pub suggestions: Vec<String>,
}

fn whole(v: &Value, key: &str) -> Option<usize> {
    v.get(key).and_then(Value::as_u64).and_then(|n| usize::try_from(n).ok())
}

/// The stop of a `spelling.next` answer's `found`, if it is one.
pub(super) fn stop_of(found: &Value) -> Option<Stop> {
    let page = u32::try_from(found.get("page")?.as_u64()?).ok()?;
    let id = u32::try_from(found.get("id")?.as_u64()?).ok()?;
    let suggestions = found
        .get("suggestions")
        .and_then(Value::as_array)
        .map(|list| list.iter().filter_map(Value::as_str).take(MOST_SUGGESTIONS).map(str::to_owned).collect())
        .unwrap_or_default();
    Some(Stop {
        page,
        id,
        nth: found.get("nth").and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok()).unwrap_or(0),
        start: whole(found, "start")?,
        end: whole(found, "end")?,
        word: found.get("word")?.as_str()?.to_owned(),
        repeated: found.get("kind").and_then(Value::as_str) == Some("repeated"),
        locked: found.get("locked").and_then(Value::as_bool) == Some(true),
        suggestions,
    })
}

/// The text before and after the characters `start..end` of `text`, on their line, at most [`CONTEXT`] characters each, with `…` where the line goes on.
pub(super) fn line_around(text: &str, start: usize, end: usize) -> (String, String) {
    let chars: Vec<char> = text.chars().collect();
    let before = chars.get(..start.min(chars.len())).unwrap_or_default();
    let line = before.iter().rposition(|c| *c == '\n').map_or(0, |at| at + 1);
    let mine = before.get(line..).unwrap_or_default();
    let from = mine.len().saturating_sub(CONTEXT);
    let mut left: String = mine.get(from..).unwrap_or_default().iter().collect();
    if from > 0 {
        left.insert(0, '\u{2026}');
    }
    let after = chars.get(end.min(chars.len())..).unwrap_or_default();
    let stop = after.iter().position(|c| *c == '\n').unwrap_or(after.len());
    let rest = after.get(..stop).unwrap_or_default();
    let mut right: String = rest.iter().take(CONTEXT).collect();
    if rest.len() > CONTEXT {
        right.push('\u{2026}');
    }
    (left, right)
}

/// The languages a walk did not check, each as `(name, why)`.
pub(super) fn unchecked_of(answer: &Value) -> Vec<(String, String)> {
    let listed = answer.get("unchecked").and_then(Value::as_array).map_or(&[][..], Vec::as_slice);
    listed
        .iter()
        .take(MOST_UNCHECKED)
        .filter_map(|each| Some((each.get("name")?.as_str()?.to_owned(), each.get("why")?.as_str()?.to_owned())))
        .collect()
}

/// Moves the walk's end `until` for a change of a word of its shape (that of `resume`): the characters that ended at `old_end` now end at `new_end`, which is
/// the start of a deletion.
pub(super) fn move_end(until: &mut Value, resume: &Value, old_end: usize, new_end: usize) {
    let same = |key: &str| until.get(key) == resume.get(key);
    if !(same("page") && same("id") && same("nth")) {
        return;
    }
    let Some(at) = whole(until, "at") else { return };
    let moved = if at >= old_end { at.saturating_sub(old_end).saturating_add(new_end) } else { at.min(new_end) };
    if let Some(map) = until.as_object_mut() {
        map.insert("at".to_owned(), moved.into());
    }
}
