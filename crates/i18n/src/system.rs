//! The languages the system prefers, for the programs that follow them (the window reads none: the apps hand it these).

use crate::limits::MAX_PREFERRED;

/// The system's preferred languages, most wanted first and at most [`MAX_PREFERRED`]: `LANGUAGE`, `LC_ALL`, `LC_MESSAGES` and `LANG` on Unix, the preferred languages of
/// Windows and macOS, the browser's `navigator.languages` on the web. Empty when the system says none.
pub fn system_languages() -> Vec<String> {
    sys_locale::get_locales().take(MAX_PREFERRED).collect()
}
