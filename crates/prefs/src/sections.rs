//! The sections of `config.toml` the engine owns: proofing, AutoCorrect, the editing languages and the theme setting, each with its defaults and caps.
//!
//! **A key is added by adding a field.** Every struct has `#[serde(default)]`, so a file without the key reads as the default, and a file with keys this build does not know keeps them
//! (craft-settings merges key by key). The store (`profile.rs`) holds no list of keys. A value that does not fit a section's types resets that section alone and says so.
//!
//! **Nothing here is trusted.** `config.toml` is a file a person, a program or an attacker can write: [`EnginePrefs::bring_into_range`] caps every list, drops every entry that is not what it
//! must be (a file name that leaves its folder, a tag that is not a language tag, an empty or very long word) and says, in words for the person, what it did.

use craft_settings::Settings;
use serde::{Deserialize, Serialize};

use super::SCHEMA_VERSION;
use super::files::{FileKind, FileName};
use super::locale::{canonical_tag, tag_of_locale};

/// The most custom dictionaries a person has (design 6.2).
pub const MAX_DICTIONARIES: usize = 32;

/// The most entries of each AutoCorrect exception list (design 6.3).
pub const MAX_EXCEPTIONS: usize = 1_000;

/// The most characters of an exception (design 6.3: typed text of at most 64 characters).
pub const MAX_EXCEPTION_CHARS: usize = 64;

/// What a dictionary's `language` says for every language.
pub const ALL_LANGUAGES: &str = "all";

/// What a program that keeps the person's settings knows of them: the sections of the engine. The window's type holds these and its own; the command line's is these alone.
///
/// A type that holds the engine's sections implements [`Prefs`] and the store works on it with no other change.
pub trait Prefs: Settings {
    /// The engine's sections.
    fn engine(&self) -> &EnginePrefs;

    /// The engine's sections, to change.
    fn engine_mut(&mut self) -> &mut EnginePrefs;

    /// Brings every value into range, and says, in words for the person, what it changed. A type with sections of its own overrides this to bring those in too and calls
    /// [`EnginePrefs::bring_into_range`] for the engine's.
    fn sanitize(&mut self) -> Vec<String> {
        self.engine_mut().bring_into_range()
    }
}
    const SCHEMA_VERSION: u32 = SCHEMA_VERSION;
/// `[proofing]`: the options of the Spelling checks (design 9.6) and the list of custom dictionaries (6.2).
    /// The file, a plain name ending in `.dic` ([`FileName`]).
    fn bring_into_range(&mut self) -> Vec<String> {
/// `[autocorrect]`: the options of AutoCorrect and AutoFormat As You Type (design 6.3, 9.8), all on at first (the owner, O3).
    fn bring_into_range(&mut self) -> Vec<String> {
    /// The editing languages of a profile that has none, taken from the system (design call): its language, or **none** when it names none. `locale` is what the
    fn bring_into_range(&mut self) -> Vec<String> {
    }
}
