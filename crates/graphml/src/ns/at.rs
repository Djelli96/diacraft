
use crate::error::Error;
use crate::limits::MAX_NAMESPACE_STEPS;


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

    pub(crate) fn children(&self) -> impl Iterator<Item = Result<At<'a>, Error>> + '_ {
        self.el.elements().map(|child| At::enter(&self.scope, child))
    }

    }

    pub(crate) fn name(&self) -> &'a str {
        self.el.local()
    }

    pub(crate) fn attr(&self, name: &str) -> Option<&'a str> {
        self.el.attr(name)
    }
}
