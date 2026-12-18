//! The namespaces of a file, and which an element is in. A prefix means what the declarations in force at it say, whatever it is called.

use diacraft_container::xml::El;
use diacraft_sheetxml::ns::{MAX_PREFIXES_PER_ELEMENT, Scope, Vocabulary};

use crate::error::Error;
use crate::limits::MAX_NAMESPACE_STEPS;

/// GraphML's own, and the one its document type names.
const GRAPHML: [&str; 2] = ["http://graphml.graphdrawing.org/xmlns", "http://graphml.graphdrawing.org/xmlns/graphml"];

/// The namespace of the elements that hold a drawing's look.
const LOOKS: &str = "http://www.yworks.com/xml/graphml";

/// Which vocabulary an element belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Space {
    Graphml,
    Looks,
    /// Another program's, or a prefix nothing binds.
    Foreign,
}

impl Space {
    fn of(uri: Option<&str>) -> Space {
        match uri.filter(|uri| !uri.is_empty()) {
            None => Space::Graphml,
            Some(uri) if GRAPHML.contains(&uri) => Space::Graphml,
            Some(LOOKS) => Space::Looks,
            Some(_) => Space::Foreign,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Names;

impl Vocabulary for Names {
    fn reads(self, uri: Option<&str>) -> bool {
        Space::of(uri) == Space::Graphml
    }
}

/// An element with the namespaces in force inside it and the vocabulary it is in.
pub(crate) struct At<'a> {
    pub(crate) el: &'a El,
    scope: Scope<Names>,
    pub(crate) space: Space,
}

impl<'a> At<'a> {
    pub(crate) fn root(el: &'a El) -> Result<At<'a>, Error> {
        At::enter(&Scope::empty(), el)
    }

    fn enter(scope: &Scope<Names>, el: &'a El) -> Result<At<'a>, Error> {
        let declared = el.attrs.iter().filter(|(name, _)| name.starts_with("xmlns:")).count();
        if declared > MAX_PREFIXES_PER_ELEMENT {
            return Err(Error::too_many(MAX_PREFIXES_PER_ELEMENT, "namespace prefixes on one element"));
        }
        let scope = scope.enter(el);
        let space = scope.classify(el, Space::of);
        if usize::try_from(scope.lookup_steps()).unwrap_or(usize::MAX) > MAX_NAMESPACE_STEPS {
            return Err(Error::too_many(MAX_NAMESPACE_STEPS, "steps to find the namespace of each name"));
        }
        Ok(At { el, scope, space })
    }

    /// The elements inside this one, in order.
    pub(crate) fn children(&self) -> impl Iterator<Item = Result<At<'a>, Error>> + '_ {
        self.el.elements().map(|child| At::enter(&self.scope, child))
    }

    /// The elements inside this one that hold a drawing's look.
    pub(crate) fn looks(&self) -> Result<Vec<At<'a>>, Error> {
        self.children().filter(|child| !child.as_ref().is_ok_and(|child| child.space != Space::Looks)).collect()
    }

    pub(crate) fn name(&self) -> &'a str {
        self.el.local()
    }

    pub(crate) fn attr(&self, name: &str) -> Option<&'a str> {
        self.el.attr(name)
    }
}
