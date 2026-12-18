//! The namespaces of a file's XML: which of them an element is in, whatever prefix the file gives it.
//!
//! Every prefix has its own stack of the declarations in scope, so a look-up is one step however many there are, and the declarations themselves are capped, for an element and for the file.

use std::collections::{BTreeSet, HashMap};

use diacraft_container::xml::El;

use crate::error::{Error, ErrorKind};
use crate::limits::{MAX_DECLARATIONS, MAX_DECLARATIONS_EACH};

const MODEL: &str = "http://www.omg.org/spec/BPMN/20100524/MODEL";
const DIAGRAM: &str = "http://www.omg.org/spec/BPMN/20100524/DI";
const BOUNDS: &str = "http://www.omg.org/spec/DD/20100524/DC";
const POINTS: &str = "http://www.omg.org/spec/DD/20100524/DI";

/// The namespace of `xsi:type` and `xsi:schemaLocation`, which every schema's file may use.
const INSTANCE: &str = "http://www.w3.org/2001/XMLSchema-instance";

/// The namespace an element is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Space {
    Model,
    Diagram,
    Bounds,
    Points,
    /// Another program's, or none.
    Foreign,
}

impl Space {
    fn of(uri: &str) -> Space {
        match uri {
            MODEL => Space::Model,
            DIAGRAM => Space::Diagram,
            BOUNDS => Space::Bounds,
            POINTS => Space::Points,
            _ => Space::Foreign,
        }
    }
}

/// The declarations in scope where a walk of the tree stands.
#[derive(Default)]
pub(crate) struct Names<'a> {
    /// What each prefix stands for, the innermost declaration last. The empty prefix is the default namespace.
    bound: HashMap<&'a str, Vec<&'a str>>,
    /// How many steps the look-ups and the declarations took.
    pub(crate) steps: u64,
}

/// The prefix an attribute declares, when it is a declaration.
fn declared(attribute: &str) -> Option<&str> {
    if attribute == "xmlns" { Some("") } else { attribute.strip_prefix("xmlns:") }
}

impl<'a> Names<'a> {
    /// Takes the declarations of `el` into scope, until [`Names::leave`]. → how many it holds.
    pub(crate) fn enter(&mut self, el: &'a El) -> usize {
        let mut count = 0_usize;
        for (name, uri) in &el.attrs {
            if let Some(prefix) = declared(name) {
                self.bound.entry(prefix).or_default().push(uri);
                count = count.saturating_add(1);
            }
        }
        self.steps = self.steps.saturating_add(u64::try_from(count).unwrap_or(u64::MAX));
        count
    }

    /// Takes the declarations of `el` out of scope again.
    pub(crate) fn leave(&mut self, el: &'a El) {
        for prefix in el.attrs.iter().filter_map(|(name, _)| declared(name)) {
            if let Some(stack) = self.bound.get_mut(prefix) {
                stack.pop();
            }
        }
    }

    /// The namespace `prefix` stands for here.
    pub(crate) fn binding(&mut self, prefix: &str) -> Option<&'a str> {
        self.steps = self.steps.saturating_add(1);
        self.bound.get(prefix)?.last().copied()
    }

    /// The namespace of the element `el`, whose own declarations are in scope.
    pub(crate) fn space(&mut self, el: &El) -> Space {
        self.binding(el.prefix()).map_or(Space::Foreign, Space::of)
    }
}

/// The walk of a whole tree before anything of it is read: every prefix has to stand for something, and the foreign namespaces that are used are collected.
#[derive(Default)]
pub(crate) struct Survey<'a> {
    pub(crate) names: Names<'a>,
    declarations: usize,
    /// The namespaces of other programs, in the order they are met, each once.
    pub(crate) foreign: Vec<&'a str>,
    seen: BTreeSet<&'a str>,
}

impl<'a> Survey<'a> {
    /// Walks `el` and what is in it. The tree is no deeper than the XML reader's limit.
    pub(crate) fn walk(&mut self, el: &'a El) -> Result<(), Error> {
        let own = self.names.enter(el);
        self.declarations = self.declarations.saturating_add(own);
        if own > MAX_DECLARATIONS_EACH {
            return Err(Error::too_large(format!("an element declares more than {MAX_DECLARATIONS_EACH} namespaces")));
        }
        if self.declarations > MAX_DECLARATIONS {
            return Err(Error::too_large(format!("the file declares more than {MAX_DECLARATIONS} namespaces")));
        }
        let uri = self.resolve(el.prefix())?;
        self.meet(uri);
        for (name, _) in el.attrs.iter().filter(|(name, _)| declared(name).is_none()) {
            if let Some((prefix, _)) = name.split_once(':') {
                let uri = self.resolve(prefix)?;
                self.meet(uri);
            }
        }
        for child in el.elements() {
            self.walk(child)?;
        }
        self.names.leave(el);
        Ok(())
    }

    /// What `prefix` stands for, or a refusal: XML with a prefix that stands for nothing is malformed. No prefix and no default namespace is no namespace.
    fn resolve(&mut self, prefix: &str) -> Result<&'a str, Error> {
        if prefix == "xml" {
            return Ok(INSTANCE);
        }
        match self.names.binding(prefix) {
            Some(uri) => Ok(uri),
            None if prefix.is_empty() => Ok(""),
            None => {
                let shown: String = prefix.chars().take(40).flat_map(char::escape_debug).collect();
                Err(Error::new(ErrorKind::NotXml, format!("the namespace prefix `{shown}` is declared nowhere")))
            }
        }
    }

    fn meet(&mut self, uri: &'a str) {
        if Space::of(uri) == Space::Foreign && uri != INSTANCE && self.seen.insert(uri) {
            self.foreign.push(uri);
        }
    }
}

#[cfg(test)]
mod tests;
