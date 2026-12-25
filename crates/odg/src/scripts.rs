//! **What a text's style says of Asian and of right-to-left words**. OpenDocument keeps the size, the weight and the slant of a text apart for each script type of its
//! characters: an attribute of `fo:` is for Latin words alone, and one of `style:` with the ending `-asian` or `-complex` is for the others. A program that finds none for a script type takes the
//! one of its own defaults (LibreOffice draws such words at 18 points).

use crate::read::values::names::Ns;

/// The attributes of `fo:` that say one thing of a text whose cell is the same for every script type, each with the attributes of `style:` that say it for the others. The weight and the slant of
/// right-to-left words are not here: they are bits of the cell `Style` of their own.
const BESIDE: [(&str, &[&str]); 3] =
    [("font-size", &["font-size-asian", "font-size-complex"]), ("font-weight", &["font-weight-asian"]), ("font-style", &["font-style-asian"])];

/// The attribute `fo:{local}` and each attribute that says the same for the words of another script type: what a writer of one writes, all with one value.
pub(crate) fn each(local: &'static str) -> impl Iterator<Item = (Ns, &'static str)> {
    let beside = BESIDE.iter().find(|(first, _)| *first == local).map_or(&[] as &[&str], |(_, beside)| beside);
    std::iter::once((Ns::Fo, local)).chain(beside.iter().map(|local| (Ns::Style, *local)))
}

/// The attribute of `fo:` that the attribute `local` of `ns` stands beside, when it is one that says the same for another script type.
pub(crate) fn first_of(ns: Ns, local: &str) -> Option<&'static str> {
    BESIDE.iter().find(|(_, beside)| ns == Ns::Style && beside.contains(&local)).map(|(first, _)| *first)
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/odg/src/scripts/tests.rs"]
mod tests;
