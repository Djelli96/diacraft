//! The source check of the ribbon and of Options, Language: a string literal that holds a letter is a word of a macro, an id,
//! a key or a line of the allowlist.
//!
//! What the macros mark but never look up is not seen here: the window's audit in the pseudo language sees it.

use std::collections::{BTreeMap, BTreeSet};

use super::extract::is_ribbon_file;
use super::source::{Literal, literals};

/// The macros whose literals are looked up, or marked to be looked up where they are drawn.
const MACROS: &[&str] = &["tl!", "tc!", "tn!", "tid!", "n_!", "nc_!"];

/// The calls whose first argument is an id, and the macros of the ribbon's tables that take one.
const ID_FIRST: &[&str] =
    &["c", "g", "heading", ".k", "transparency!", "pattern!", "shadow!", "weight!", "dash!", "effect_none!", "marker!", "dash_style!"];

/// The calls whose second argument is a caption.
const CAPTION_SECOND: &[&str] = &["g", "heading", "transparency!", "pattern!", "shadow!", "weight!", "dash!", "effect_none!"];

/// The problems of the ribbon's files among `files`: literals outside the macros, and lines of `allow` that cover none.
pub fn problems(files: &[(String, String)], allow: &str) -> Vec<String> {
    let entries = entries(allow);
    let mut used = BTreeSet::new();
    let mut found = Vec::new();
    for (path, text) in files.iter().filter(|(path, _)| is_ribbon_file(path)) {
        let lines: Vec<&str> = text.lines().collect();
        for literal in literals(text).iter().filter(|l| !passes(l)) {
            let line = literal.line.checked_sub(1).and_then(|i| lines.get(i)).map_or("", |l| l.trim());
            if let Some(&at) = entries.get(&(path.as_str(), line)) {
                used.insert(at);
                continue;
            }
            found.push(format!(
                "{path}:{}: `{}` is not looked up: write it in `tc!(\"ribbon\", …)` or `n_!(…)`, or allow the line in {}",
                literal.line,
                literal.text,
                super::ALLOW
            ));
        }
    }
    for ((path, line), at) in entries {
        if !used.contains(&at) {
            found.push(format!("{}:{at}: the entry `{path} :: {line}` covers no line that needs it", super::ALLOW));
        }
    }
    found
}

/// The entries of the allowlist: (path, line) to the line of the allowlist that holds it.
fn entries(allow: &str) -> BTreeMap<(&str, &str), usize> {
    allow
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty() && !l.starts_with('#'))
        .filter_map(|(i, l)| l.split_once(" :: ").map(|(path, line)| ((path.trim(), line.trim()), i + 1)))
        .collect()
}

/// Whether `literal` may stand outside a macro.
pub fn passes(literal: &Literal) -> bool {
    let plain = without_placeholders(&literal.text);
    if !plain.chars().any(char::is_alphabetic) || MACROS.contains(&literal.callee()) {
        return true;
    }
    if is_caption_place(literal) {
        return false;
    }
    is_id_place(literal) || literal.text.starts_with("{\"") || is_id(&plain) || is_key(&plain)
}

/// A place the ribbon's tables give a caption: never an id, whatever the text looks like.
fn is_caption_place(literal: &Literal) -> bool {
    let arg = literal.call().map_or(0, |c| c.arg);
    let callee = literal.callee();
    (arg == 0 && matches!(callee, ".l" | ".g"))
        || (arg == 1 && CAPTION_SECOND.contains(&callee))
        || (literal.field.as_deref() == Some("label") && matches!(callee, "Tab" | "Group"))
        || (literal.field.as_deref() == Some("text") && callee == "Caption")
}

/// A place that takes an id, a key or a word that is never shown.
fn is_id_place(literal: &Literal) -> bool {
    let arg = literal.call().map_or(0, |c| c.arg);
    (arg == 0 && ID_FIRST.contains(&literal.callee()))
        || matches!(literal.field.as_deref(), Some("id" | "key"))
        || literal.callee() == "ContainerMargin"
}

/// Whether `text` reads as an id: no white space, and either lower case first (a command, a parameter, a file) or CamelCase with
/// two capitals or more.
fn is_id(text: &str) -> bool {
    let id_character = |c: char| c.is_ascii_alphanumeric() || "_-.:/#@".contains(c);
    if !text.chars().all(id_character) {
        return false;
    }
    text.chars().next().is_some_and(|c| !c.is_ascii_uppercase()) || text.chars().filter(char::is_ascii_uppercase).count() >= 2
}

/// Whether `text` is a KeyTip (`H`, `M1`) or a shortcut (`Ctrl+S`).
fn is_key(text: &str) -> bool {
    let tip = text.len() <= 3 && text.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit());
    tip || (text.contains('+') && !text.contains(char::is_whitespace))
}

/// `text` without its `{…}` placeholders.
fn without_placeholders(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut depth = 0usize;
    for c in text.chars() {
        match c {
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            other if depth == 0 => out.push(other),
            _ => {}
        }
    }
    out
}
