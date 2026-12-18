//! The catalogs given to a program while it runs: the browser build carries none and fetches the one its window shows.
//!
//! Each language is given once. The catalogs of a program live to its end, so what is replaced is never freed, and the number of them is at most the number of offered
//! languages.

use std::sync::{Mutex, PoisonError};

use crate::active::{catalogs, current, install, set_language};
use crate::caps::cap_catalog;
use crate::catalogs::{CATALOG_ASSETS, Catalogs};
use crate::limits::MAX_CATALOG_BYTES;

/// The catalog texts given so far, by code.
static GIVEN: Mutex<Vec<(String, String)>> = Mutex::new(Vec::new());

/// Whether texts of the language `code` can be looked up: the program carries its catalog, or it has been given. English always can.
pub fn has_rows(code: &str) -> bool {
    catalogs().has_rows(code)
}

/// Gives the program the catalog of the offered language `code` and looks texts up in it from now on. The language texts are shown in stays. A language the program
/// has the rows of already takes nothing.
///
/// # Errors
///
/// A code that is not offered, or a text longer than a catalog may be.
pub fn provide(code: &str, text: &str) -> Result<(), String> {
    if !CATALOG_ASSETS.iter().any(|(offered, _)| *offered == code) {
        return Err(format!("`{code}` is not a language this program is offered in"));
    }
    if has_rows(code) {
        return Ok(());
    }
    if text.len() > MAX_CATALOG_BYTES {
        return Err(format!("the catalog is past the {MAX_CATALOG_BYTES} bytes a catalog may have"));
    }
    let (text, left_out) = cap_catalog(text);
    for problem in left_out {
        log::warn!("interface translation ({code}): {problem}");
    }
    let mut given = GIVEN.lock().unwrap_or_else(PoisonError::into_inner);
    given.retain(|(held, _)| held != code);
    given.push((code.to_owned(), text));
    let shown = catalogs().info(current()).code;
    let (next, problems) = Catalogs::overlaid(&given);
    for problem in problems {
        log::warn!("interface translation: {problem}");
    }
    let next = install(next);
    if let Some(language) = next.lang(shown) {
        set_language(language);
    }
    Ok(())
}
