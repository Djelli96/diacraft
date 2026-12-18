//! Custom dictionaries and the Ignore All list (design 6.2 and 7.5).
//!
//! A custom dictionary is a word list of the person and the languages it serves. Its file format, its caps and its list of entries are the settings store's
//! (`diacraft_prefs`), so that the store writes what the checker reads. Words are matched by their lower-case, composed (NFC) form, as craft-proof matches its own.
//! Ignore All is a list for the open drawing alone: it is not a file, and it serves every language.

use std::collections::HashSet;

use diacraft_doc::lang::Tag;
use icu_normalizer::ComposingNormalizerBorrowed;

/// A custom dictionary as the settings list it: its name, its file, the language it serves (`all` or a tag) and whether Add writes to it.
pub use diacraft_prefs::DictionaryEntry as Dictionary;
/// The most custom dictionaries a person has.
pub use diacraft_prefs::MAX_DICTIONARIES;
/// Why a word list or a word is refused, in words for the person.
pub use diacraft_prefs::words::WordError as DictError;
/// A word list read: its lines, its words and the lines it skipped.
pub use diacraft_prefs::words::WordFile as WordList;
/// `text` if it is one word: at most 64 characters, no space, control character or invisible mark.
pub use diacraft_prefs::words::check_word;
/// The most bytes of a word list and the most words of one.
pub use diacraft_prefs::words::{MAX_DICT_FILE_BYTES as MAX_DICT_FILE, MAX_WORDS as MAX_DICT_WORDS};

/// Reads a word list: UTF-8 or UTF-16 with a byte order mark, one word a line, `#` a comment.
///
/// # Errors
///
/// [`DictError`] when the bytes are past a cap or are not text.
pub fn read(bytes: &[u8]) -> Result<WordList, DictError> {
    diacraft_prefs::words::read(bytes)
}

/// The list as UTF-8 text, one line each, as the settings store writes it.
pub fn write(list: &WordList) -> Vec<u8> {
    list.render()
}

/// The form a word is matched by: lower case, then composed (NFC).
pub fn word_key(word: &str) -> String {
    let lower = word.to_lowercase();
    ComposingNormalizerBorrowed::new_nfc().normalize(&lower).into_owned()
}

/// Whether a dictionary for `language` (`all`, or a tag) serves a run in `run`: the tag itself, and any tag that extends it (`en` serves `en-US` and `en-GB`;
/// `en-US` serves `en-US` alone). Case is not looked at.
pub fn serves(language: &str, run: &Tag) -> bool {
    if language.eq_ignore_ascii_case(diacraft_prefs::ALL_LANGUAGES) {
        return true;
    }
    let run = run.as_str();
    match run.get(..language.len()) {
        Some(head) if head.eq_ignore_ascii_case(language) => matches!(run.as_bytes().get(language.len()), None | Some(b'-')),
        _ => false,
    }
}

/// The custom dictionaries that are read, in the order the person keeps them.
#[derive(Debug, Default)]
pub struct CustomDictionaries {
    lists: Vec<Loaded>,
}

#[derive(Debug)]
struct Loaded {
    entry: Dictionary,
    keys: HashSet<String>,
}

impl CustomDictionaries {
    /// Takes the words of `list` as the dictionary `entry`. `false` when [`MAX_DICTIONARIES`] are held already.
    pub fn add(&mut self, entry: Dictionary, list: &WordList) -> bool {
        if self.lists.len() >= MAX_DICTIONARIES {
            return false;
        }
        let keys = list.words().map(word_key).collect();
        self.lists.push(Loaded { entry, keys });
        true
    }

    /// The count of dictionaries held.
    pub fn len(&self) -> usize {
        self.lists.len()
    }

    /// Whether none is held.
    pub fn is_empty(&self) -> bool {
        self.lists.is_empty()
    }

    /// The entries, in order.
    pub fn entries(&self) -> impl Iterator<Item = &Dictionary> {
        self.lists.iter().map(|loaded| &loaded.entry)
    }

    /// Whether `word` is in a dictionary that serves a run in `language`.
    pub fn contains(&self, word: &str, language: &Tag) -> bool {
        let mut key = None;
        self.lists.iter().filter(|loaded| serves(&loaded.entry.language, language)).any(|loaded| {
            let key = key.get_or_insert_with(|| word_key(word));
            loaded.keys.contains(key.as_str())
        })
    }
}

/// The words Ignore All put aside for the open drawing. It is not saved, and another drawing starts with an empty one.
#[derive(Debug, Default)]
pub struct IgnoreList {
    keys: HashSet<String>,
}

impl IgnoreList {
    /// Adds `word`. `Ok(false)` when it is there already, in any case.
    ///
    /// # Errors
    ///
    /// [`DictError`] when `word` is not one word, or the list is full.
    pub fn add(&mut self, word: &str) -> Result<bool, DictError> {
        let key = word_key(check_word(word)?);
        if self.keys.contains(&key) {
            return Ok(false);
        }
        if self.keys.len() >= MAX_DICT_WORDS {
            return Err(DictError::TooMany);
        }
        self.keys.insert(key);
        Ok(true)
    }

    /// Whether `word` is ignored.
    pub fn contains(&self, word: &str) -> bool {
        !self.keys.is_empty() && self.keys.contains(&word_key(word))
    }

    /// The count of words.
    pub fn len(&self) -> usize {
        self.keys.len()
    }

    /// Whether no word is ignored.
    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }

    /// Forgets every word, for another drawing.
    pub fn clear(&mut self) {
        self.keys.clear();
    }
}
