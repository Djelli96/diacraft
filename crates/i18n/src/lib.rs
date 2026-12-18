//! The languages DiaCraft's window is offered in: the catalogs built in, the language texts are shown in, the lookups, and the choice of a language from what the system prefers.
//!
//! * [`LangInfo`] and [`offered`]: the languages, English first. They come from `i18n/languages.toml`, and each one's catalog is `i18n/app/locales/<code>/diacraft.tsv`; both are
//!   built into the program by `build.rs`.
//! * [`Catalogs`]: the catalogs of those languages and the lookups in them. A row is `context`, the English text and its translation; the English text is the key. A text with no
//!   row is shown in English, and nothing here fails.
//! * [`current`], [`set_language`] and the macros [`tl!`], [`tc!`], [`tn!`], [`tid!`], [`n_!`] and [`nc_!`]: the window sets its language before it draws a frame, and the
//!   macros look texts up in it.
//! * [`best_match`] and [`Catalogs::negotiate`]: the offered language that fits the system's preferred languages, as say.
//!   [`system_languages`] reads them; only the programs do, and they hand the result to the window.
//! * [`use_folder`]: a person's folder of catalogs read at start, to see a correction before it is built in.
//! * [`provide`]: the catalog of one language given while the program runs. The browser build carries none ([`CATALOG_ASSETS`] names the files its site serves).
//! * [`limits`]: the numbers that bound a catalog, a tag and a list of preferred languages.
//!
//! **The crate holds no window type and never panics.** A catalog, a tag and a list are held to [`limits`] on every path they arrive by.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

mod active;
mod caps;
mod catalogs;
mod fetched;
mod folder;
mod lang;
pub mod limits;
mod macros;
mod negotiate;
mod system;

pub use active::{catalogs, context_text, count, current, install, label, offered, set_language, text};
pub use caps::cap_catalog;
pub use catalogs::{CATALOG_ASSETS, Catalogs};
pub use craft_i18n::Lang;
pub use fetched::{has_rows, provide};
pub use folder::use_folder;
pub use lang::{AUTO, DEFAULT_SETTING, ENGLISH, ENGLISH_CODE, LangInfo};
pub use negotiate::best_match;
pub use system::system_languages;
