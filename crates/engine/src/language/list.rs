//! The languages a person can pick, the person's own first (`language.list`).
//!
//! **What is listed.** Every tag the table lists ([`diacraft_doc::lang::known`]), the person's editing languages and the languages the open drawing holds, each once, by its English name.
//! The editing languages stand first, in the order the person keeps them, so the preferred one is the first entry. A filter keeps the entries whose tag or name holds its words, in any case.

use diacraft_doc::lang::{self, Tag};
use diacraft_sort::SharedSort as _;

/// One entry of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ListedLanguage {
    pub tag: Tag,
    /// The tag's English name (`English (United Kingdom)`), or the tag itself for no name.
    pub name: String,
    /// Whether it is one of the person's editing languages.
    pub editing: bool,
    /// Whether the open drawing holds it.
    pub in_document: bool,
}

/// What a list is asked for.
pub(crate) struct Ask<'a> {
    /// The person's editing languages, the preferred one first.
    pub editing: &'a [Tag],
    /// The languages the open drawing holds, sorted.
    pub document: &'a [Tag],
    /// Words the tag or the name must hold, in any case; none keeps every entry.
    pub filter: Option<&'a str>,
    /// Only the languages the open drawing holds.
    pub only_document: bool,
}

/// The list `ask` names: the person's editing languages in their order, then the rest by English name.
pub(crate) fn list_languages(ask: &Ask<'_>) -> Vec<ListedLanguage> {
    let mut tags: Vec<Tag> = lang::known().iter().filter_map(|text| lang::parse(text).ok()).collect();
    for tag in ask.editing.iter().chain(ask.document) {
        if !tags.contains(tag) {
            tags.push(tag.clone());
        }
    }
    let needle = ask.filter.map(str::to_lowercase).filter(|words| !words.is_empty());
    let mut entries: Vec<(Option<usize>, ListedLanguage)> = tags
        .into_iter()
        .map(|tag| {
            let rank = ask.editing.iter().position(|own| *own == tag);
            let in_document = ask.document.contains(&tag);
            (rank, ListedLanguage { name: lang::english_name(&tag), editing: rank.is_some(), in_document, tag })
        })
        .filter(|(_, entry)| !ask.only_document || entry.in_document)
        .filter(|(_, entry)| {
            needle.as_deref().is_none_or(|words| entry.name.to_lowercase().contains(words) || entry.tag.as_str().to_lowercase().contains(words))
        })
        .collect();
    entries.shared_sort_by(|a, b| match (a.0, b.0) {
        (Some(x), Some(y)) => x.cmp(&y),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => a.1.name.cmp(&b.1.name).then_with(|| a.1.tag.cmp(&b.1.tag)),
    });
    entries.into_iter().map(|(_, entry)| entry).collect()
}
