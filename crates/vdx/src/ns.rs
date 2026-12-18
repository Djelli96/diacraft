//! The namespaces of the format, and where an element stands in them.

use diacraft_container::xml::El;
use diacraft_sheetxml::{Vocabulary, ns};

use crate::error::Error;

/// The core namespaces: the 2003 edition's, the one the 2007 reference prints, and the 2002 edition's. A document with no namespace at all is a 2002 one.
const CORE: [&str; 3] = [
    "http://schemas.microsoft.com/visio/2003/core", // brand-ok: a namespace the format defines
    "http://schemas.microsoft.com/visio/2007/core", // brand-ok: a namespace the format defines
    "urn:schemas-microsoft-com:office:visio",       // brand-ok: a namespace the format defines
];

/// The namespaces later editions put their new cells in, beside the core ones: the 2007 edition's, the 2010 edition's, and a third spelling of the 2010
/// one that a file may hold.
const EXTENSION: [&str; 3] = [
    "http://schemas.microsoft.com/visio/2006/extension", // brand-ok: a namespace the format defines
    "http://schemas.microsoft.com/office/visio/2010/extension", // brand-ok: a namespace the format defines
    "http://schemas.microsoft.com/office/visio/2009/7/extension", // brand-ok: a namespace the format defines
];

/// The root element of the format.
pub(crate) const ROOT: &str = "VisioDocument"; // brand-ok: the root element the format defines

/// Which vocabulary an element belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Space {
    Core,
    Extension,
    /// Another program's, or a prefix nothing binds.
    Foreign,
}

impl Space {
    /// The vocabulary the namespace `uri` names, compared as text. The reference prints the names with `https://` too.
    pub(crate) fn of(uri: Option<&str>) -> Space {
        let Some(uri) = uri.filter(|uri| !uri.is_empty()) else { return Space::Core };
        let named = |known: &&str| uri == *known || uri.strip_prefix("https:").is_some_and(|rest| known.strip_prefix("http:") == Some(rest));
        if CORE.iter().any(named) {
            Space::Core
        } else if EXTENSION.iter().any(named) {
            Space::Extension
        } else {
            Space::Foreign
        }
    }

    pub(crate) fn is_ours(self) -> bool {
        self != Space::Foreign
    }
}

/// The vocabulary of a legacy XML drawing, for the shared scope of namespaces.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Legacy;

impl Vocabulary for Legacy {
    fn reads(self, uri: Option<&str>) -> bool {
        Space::of(uri).is_ours()
    }
}

/// The namespaces in force at an element.
pub(crate) type Scope = diacraft_sheetxml::Scope<Legacy>;

/// The scope inside `el`, and the vocabulary `el` is in. An element that declares more prefixes than any writer does is refused: each is held while its
/// children are read.
pub(crate) fn enter(sc: &Scope, el: &El) -> Result<(Scope, Space), Error> {
    let declared = el.attrs.iter().filter(|(name, _)| name.starts_with("xmlns:")).count();
    if declared > ns::MAX_PREFIXES_PER_ELEMENT {
        return Err(Error::TooMuch { what: "namespace prefixes on one element", most: ns::MAX_PREFIXES_PER_ELEMENT as u64 });
    }
    let inside = sc.enter(el);
    let space = inside.classify(el, Space::of);
    Ok((inside, space))
}

/// Whether `el` is a root of the format, whatever edition wrote it.
pub(crate) fn is_root(el: &El) -> bool {
    el.is(ROOT) && enter(&Scope::empty(), el).is_ok_and(|(_, space)| space == Space::Core)
}

#[cfg(test)]
mod tests;
