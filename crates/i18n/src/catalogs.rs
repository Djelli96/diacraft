//! The catalogs of the languages built in (or read from a folder) and the lookups in them.

use std::collections::HashSet;
use std::fmt::Write as _;
use std::sync::OnceLock;

use craft_i18n::catalog::{escape, parse};
use craft_i18n::{I18n, Lang};

use crate::caps::cap_catalog;
use crate::lang::{ENGLISH, LangInfo};
use crate::limits::MAX_LOCALES;
use crate::negotiate::best_match;

// `OFFERED` (the languages, by code) and `EMBEDDED` (their catalogs), written by `build.rs` from `i18n/languages.toml`.
include!(concat!(env!("OUT_DIR"), "/languages.rs"));

/// The catalogs of the languages the program is offered in, English first, ready for lookups.
///
/// A lookup that finds no row gives the English text back: nothing here fails. A [`Lang`] is the language of one `Catalogs` and means nothing in another.
pub struct Catalogs {
    i18n: I18n,
    /// English first, then the offered languages by code.
    infos: Vec<LangInfo>,
    /// The language of each of `infos`.
    langs: Vec<Lang>,
    /// The codes whose catalog holds rows: English has none to need.
    rowed: Vec<String>,
}

impl Catalogs {
    /// The catalogs built into the program: the languages of `i18n/languages.toml` with `app = "offered"`.
    pub fn embedded() -> &'static Catalogs {
        static EMBEDDED_CATALOGS: OnceLock<Catalogs> = OnceLock::new();
        EMBEDDED_CATALOGS.get_or_init(|| {
            let codes: Vec<&str> = OFFERED.iter().map(|info| info.code).collect();
            let (i18n, problems) = I18n::new(EMBEDDED, &codes);
            log_problems("built-in", &problems);
            let rowed = EMBEDDED.iter().filter(|(_, _, own)| holds_rows(own)).map(|(code, _, _)| (*code).to_owned()).collect();
            Catalogs::assemble(i18n, OFFERED.to_vec(), rowed)
        })
    }

    /// Catalogs of English and one locale whose catalog is `text`, held to the numbers of [`crate::limits`]. For a test, which gives it to [`crate::install`], and for a
    /// preview. The locale's code is its name in the list, and its text and the code live to the end of the program.
    pub fn from_owned(locale: &str, text: &str) -> Catalogs {
        let code = locale.to_ascii_lowercase();
        let (text, problems) = cap_catalog(text);
        log_problems(&code, &problems);
        let rowed = if holds_rows(&text) { vec![code.clone()] } else { Vec::new() };
        let (i18n, problems) = I18n::from_owned([(code.clone(), String::new(), text)], &[code.as_str()]);
        log_problems(&code, &problems);
        let code: &'static str = Box::leak(code.into_boxed_str());
        Catalogs::assemble(i18n, vec![LangInfo { code, name: code, rtl: false, scripts: &["Latn"], ai: false }], rowed)
    }

    /// The built-in catalogs with the rows of `folders` over them: for each (code, text) of a built-in language, the text's rows win over the built-in ones and the rows it
    /// lacks stay. A code that is no built-in language is left out, named in the problems.
    pub(crate) fn overlaid(folders: &[(String, String)]) -> (Catalogs, Vec<String>) {
        let mut problems = Vec::new();
        let mut owned = Vec::new();
        for &(code, shared, own) in EMBEDDED {
            let text = match folders.iter().find(|(c, _)| c.as_str() == code) {
                Some((_, over)) => {
                    let (text, found) = merged(code, over, own);
                    problems.extend(found.into_iter().map(|p| format!("{code}: {p}")));
                    text
                }
                None => own.to_owned(),
            };
            owned.push((code.to_owned(), shared.to_owned(), text));
        }
        let rowed = owned.iter().filter(|(_, _, own)| holds_rows(own)).map(|(code, _, _)| code.clone()).collect();
        for (code, _) in folders {
            if !OFFERED.iter().any(|info| info.code == code.as_str()) {
                problems.push(format!("{code}: not a language of this program; left out"));
            }
        }
        let codes: Vec<&str> = OFFERED.iter().map(|info| info.code).collect();
        let (i18n, found) = I18n::from_owned(owned, &codes);
        problems.extend(found);
        (Catalogs::assemble(i18n, OFFERED.to_vec(), rowed), problems)
    }

    fn assemble(i18n: I18n, extra: Vec<LangInfo>, rowed: Vec<String>) -> Catalogs {
        let mut infos = vec![ENGLISH];
        infos.extend(extra.into_iter().take(MAX_LOCALES));
        let langs = infos.iter().map(|info| i18n.from_code(info.code).unwrap_or(Lang::EN)).collect();
        Catalogs { i18n, infos, langs, rowed }
    }

    /// Whether the texts of `code` can be looked up: English always, and a language whose catalog has a row here.
    pub fn has_rows(&self, code: &str) -> bool {
        code == ENGLISH.code || self.rowed.iter().any(|held| held == code)
    }

    /// The languages offered: English first, then the others by code.
    pub fn offered(&self) -> &[LangInfo] {
        &self.infos
    }

    /// The language with this code (any case), when it is offered. In a debug build `pseudo` is one too: the language that marks every text it looks up, for a person
    /// to see what is not translated. It is not in [`Catalogs::offered`].
    pub fn lang(&self, code: &str) -> Option<Lang> {
        self.i18n.from_code(code.trim())
    }

    /// What is known of `lang`: English for a language that is not offered.
    pub fn info(&self, lang: Lang) -> &LangInfo {
        self.langs.iter().position(|l| *l == lang).and_then(|at| self.infos.get(at)).unwrap_or(&ENGLISH)
    }

    /// The language that fits the system's `preferred` languages, most wanted first ([`best_match`]); English when none does.
    pub fn negotiate(&self, preferred: &[&str]) -> Lang {
        let codes: Vec<&str> = self.infos.iter().map(|info| info.code).collect();
        best_match(preferred, &codes).and_then(|at| self.langs.get(at)).copied().unwrap_or(Lang::EN)
    }

    /// `source` in `lang`, or `source` itself.
    pub fn t<'a>(&'a self, lang: Lang, source: &'a str) -> &'a str {
        self.i18n.t(lang, source)
    }

    /// `source` in `lang` for a `context` (`ribbon`): the context's row, then the plain row, then `source`.
    pub fn tc<'a>(&'a self, lang: Lang, context: &str, source: &'a str) -> &'a str {
        self.i18n.tc(lang, context, source)
    }

    /// A command's label by its `id`: the `@id` row, then the plain row of the English `label`, then `label`.
    pub fn tid<'a>(&'a self, lang: Lang, id: &str, label: &'a str) -> &'a str {
        self.i18n.tid(lang, id, label)
    }

    /// The translation of (`context`, `source`) and nothing else: `None` when `lang` has no row for it.
    pub fn get<'a>(&'a self, lang: Lang, context: &str, source: &'a str) -> Option<&'a str> {
        self.i18n.get(lang, context, source)
    }

    /// The wording of a count: `one` for 1 and `other` for the rest in English, the forms of `lang`'s rows otherwise, with `{n}` filled in.
    pub fn count(&self, lang: Lang, n: u64, one: &str, other: &str) -> String {
        self.i18n.trn(lang, n, one, other)
    }

    /// What is wrong with the catalogs, one line for each row left out: `<locale>/<common|app>: line N: …`.
    pub fn problems(&self) -> Vec<String> {
        self.i18n.check_all()
    }
}

/// Whether catalog text holds a row: a line that is not blank and not a comment.
fn holds_rows(text: &str) -> bool {
    text.lines().any(|line| !line.trim().is_empty() && !line.starts_with('#'))
}

/// The rows of `over` over those of `base` for the locale `code`, as catalog text: a row of `over` wins, and a row of `base` that `over` has no row for stays. The problems are
/// the rows of `over` that were left out.
fn merged(code: &str, over: &str, base: &str) -> (String, Vec<String>) {
    let forms = craft_i18n::plural_forms(code);
    let (mine, problems) = parse(over, forms);
    let (theirs, _) = parse(base, forms);
    let held: HashSet<(&str, &str)> = mine.iter().map(|row| (row.context.as_str(), row.source.as_str())).collect();
    let mut out = String::new();
    for row in mine.iter().chain(theirs.iter().filter(|row| !held.contains(&(row.context.as_str(), row.source.as_str())))) {
        let _ = writeln!(out, "{}\t{}\t{}", escape(&row.context), escape(&row.source), escape(&row.translation));
    }
    (out, problems)
}

fn log_problems(what: &str, problems: &[String]) {
    for problem in problems {
        log::warn!("interface translation ({what}): {problem}");
    }
}
