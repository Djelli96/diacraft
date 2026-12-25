//! The IDs a command's answer holds, as the window reads them.

use serde_json::Value;

/// The `ID` an answer holds under `key`, when it is a number that is one.
pub(crate) fn id_of(answer: &Value, key: &str) -> Option<u32> {
    answer.get(key).and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok())
}

/// The `ID`s an answer lists under `key`; entries that are no `ID` are left out, and nothing listed is none.
pub(crate) fn ids_of(answer: &Value, key: &str) -> Vec<u32> {
    answer
        .get(key)
        .and_then(Value::as_array)
        .map(|list| list.iter().filter_map(|v| v.as_u64().and_then(|n| u32::try_from(n).ok())).collect())
        .unwrap_or_default()
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/ui-egui/src/answer/tests.rs"]
mod tests;
