//! The command line's settings: the person's profile, opened for the commands that run a session of this process, and saved when the command ends.
//!
//! `run` and `mcp` (a session of its own: not `--connect`, which drives the window's session and its settings) open the same `config.toml` the window opens, through
//! the engine's `Profile<EnginePrefs>`: the command line holds the engine's sections and keeps the window's own keys as they are. **`DIACRAFT_NO_PREFS`** (set to anything) and
//! an empty **`DIACRAFT_CONFIG_DIR`** open it in memory, so that nothing is read or written, which is what a script or an agent that must not touch the person's settings sets;
//! `DIACRAFT_CONFIG_DIR` set to a folder moves it there. What is wrong with the profile (a file broken, too big or from a newer build, a folder that cannot be written) is said once
//! on standard error and the command goes on with the defaults or the file's values. The other commands (`commands`, `oracle`, `export`, `convert`, `roundtrip`, `compare`) open none.
//!
//! **The editing languages** (`[language]`) are given to the session, which makes new drawings in the first; a command of the session may change them (`language.editing`), and
//! [`close`] saves what it left.
//!
//! **The proofing settings** (`[proofing]` and the word lists) are given to the session, and each change a command makes is saved as it is made ([`sink_of`]), so that a
//! server killed by its client loses none.
//!
//! **Apply Theme to New Shapes** (`[themes]`) is a setting a command of the session changes (`theme.apply_to_new_shapes`): `main` gives the command a copy of the section, the command's
//! session works by it and leaves in it what it holds at the end, a step that failed or not, and [`close`] saves it.

use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use diacraft_engine::prefs::{EnginePrefs, Profile, ThemesPrefs, dictionaries_dir_from_env};
use diacraft_engine::proof::{ProfileSink, ProofingSetup, installed_packs_dir};

use crate::args::{Action, Mode};

/// What a session of this process takes from the person's settings and, for the theme settings, leaves in them.
#[derive(Default)]
pub struct Person {
    pub themes: ThemesPrefs,
    /// The editing languages a new drawing is made in, the first of them (none for a run with no profile).
    pub languages: Vec<String>,
    /// The proofing options, word lists and dictionary folders (the defaults for a run with no profile).
    pub proofing: ProofingSetup,
    /// Where each change of them is saved (none for a run with no profile).
    pub sink: Option<ProfileSink>,
    /// What a command of the session left the editing languages as, when one changed them.
    pub changed_languages: Option<Vec<String>>,
}

/// What a command's session starts with: the profile's, or the defaults for a command that opened none.
pub fn person_of(shared: Option<&Shared>) -> Person {
    person_with(shared, dictionaries_dir_from_env())
/// The profile of a process, shared by the session's saves and the end of the command.
pub type Shared = Arc<Mutex<Profile<EnginePrefs>>>;

/// Whether `action` runs a session of this process, which reads the person's settings.
pub fn wants_profile(action: &Action) -> bool {
    matches!(action, Action::Run(_) | Action::Mcp(Mode::Headless | Mode::Auto))
}

/// The profile of this process's environment, and what is wrong with it, one sentence each, for standard error.
pub fn open() -> (Shared, Vec<String>) {
    let (profile, report) = Profile::<EnginePrefs>::open_from_env();
    (Arc::new(Mutex::new(profile)), report.notes)
}

/// Saves each change of the proofing settings at once.
pub fn sink_of(profile: Shared) -> ProfileSink {
    Arc::new(move |change| {
        let mut profile = profile.lock().unwrap_or_else(PoisonError::into_inner);
        profile.save_change(change).map_err(|e| e.to_string())?;
        profile.flush().map_err(|e| e.to_string())
    })
}

}

/// [`person_of`] with the folder of the dictionaries the person adds, when the settings are kept.
fn person_with(shared: Option<&Shared>, dictionaries: Option<PathBuf>) -> Person {
    let Some(shared) = shared else { return Person::default() };
        let profile = shared.lock().unwrap_or_else(PoisonError::into_inner);
        let mut proofing = ProofingSetup::from_profile(&*profile);
        proofing.person_dictionaries = dictionaries.filter(|_| profile.is_persistent());
        // The packs a download holds beside the program are read whether or not the person's settings are kept.
        proofing.shipped_dictionaries = installed_packs_dir();
    Person {
        themes: profile.get().themes.clone(),
        languages: profile.session_languages(),
        proofing,
        sink: Some(sink_of(Arc::clone(shared))),
        changed_languages: None,
    }
}

/// Saves the profile as the command ends, with the theme settings and the editing languages as the command left them: what could not be saved is said, a profile that was read-only
/// is not told of again (it was told of when it opened).
pub fn close(shared: &Shared, themes: ThemesPrefs, languages: Option<Vec<String>>) -> Option<String> {
    let mut profile = shared.lock().unwrap_or_else(PoisonError::into_inner);
    if profile.get().themes != themes {
        profile.update(|p| p.themes = themes);
    }
    if let Some(languages) = languages {
        profile.update(|p| p.language.editing = languages);
    }
    match profile.flush() {
        Ok(()) | Err(diacraft_engine::prefs::PrefsError::ReadOnly(_)) => None,
        Err(e) => Some(format!("the settings were not saved: {e}")),
    }
}

#[cfg(test)]
mod tests;
