//! **A background page named exactly `Page 1`** is written with no `style:display-name`: LibreOffice takes a master page of that display name for one of its own, and shows
//! the page in its own size. The `style:name` it has then, `Page_20_1`, is the name with its blank encoded as ODF encodes one, and a reader shows the name of a master page that has no display name.

/// The name of the page.
const SHOWN: &str = "Page 1";

/// The name of its master page.
const ENCODED: &str = "Page_20_1";

/// The `style:display-name` of the master page `master` of a background page called `page`, `None` where its name says it.
pub(crate) fn display_of(master: &str, page: &str) -> Option<String> {
    (master != ENCODED || page != SHOWN).then(|| page.to_owned())
}

/// Whether a background page called `page` is to have the master page name that its own name makes, whatever name its master page had.
pub(crate) fn names_its_master(page: &str) -> bool {
    page == SHOWN
}

/// The name of the background page of a master page, from its display name and its name.
pub(crate) fn read(display: Option<&str>, master: &str) -> String {
    display.unwrap_or(if master == ENCODED { SHOWN } else { master }).to_owned()
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/odg/src/page_one/tests.rs"]
mod tests;
