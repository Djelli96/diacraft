//! The namespaces in scope at a tag of a part that is scanned and not parsed.

use std::collections::HashMap;

use diacraft_container::xml::scan::AttrSpan;

use crate::read::values::names::{Ns, ns_of_uri};

/// The prefixes bound at the tag looked at. A prefix is looked up in one step, however many a part binds.
#[derive(Debug, Default)]
pub(super) struct Scopes {
    /// The namespaces of each prefix, the innermost last.
    bound: HashMap<String, Vec<Ns>>,
    /// The prefix of each binding in force with the depth of the element that makes it, the innermost last. A prefix bound to a namespace the scan reads nothing in is left out until it
    /// hides one.
    open: Vec<(usize, String)>,
}

impl Scopes {
    /// Goes to the start tag of an element at `depth` of `part`, whose attributes are `attrs`: what the elements before it at that depth or below bound is out of scope.
    pub(super) fn enter(&mut self, part: &[u8], depth: usize, attrs: &[AttrSpan]) {
        while let Some((_, prefix)) = self.open.pop_if(|(at, _)| *at >= depth) {
            if let Some(bound) = self.bound.get_mut(&prefix) {
                bound.pop();
            }
        }
        for attr in attrs {
            let name = text(part, attr.name);
            let Some(prefix) = name.strip_prefix("xmlns:").or_else(|| (name == "xmlns").then_some("")) else { continue };
            let ns = ns_of_uri(text(part, attr.value));
            if ns != Ns::Other || self.bound.get(prefix).is_some_and(|bound| !bound.is_empty()) {
                self.bound.entry(prefix.to_owned()).or_default().push(ns);
                self.open.push((depth, prefix.to_owned()));
            }
        }
    }

    /// The namespace and the local name of an element.
    pub(super) fn element<'n>(&self, name: &'n str) -> (Ns, &'n str) {
        let (prefix, local) = name.split_once(':').unwrap_or(("", name));
        (self.of(prefix), local)
    }

    /// The namespace and the local name of an attribute, which is in none without a prefix.
    pub(super) fn attribute<'n>(&self, name: &'n str) -> (Ns, &'n str) {
        name.split_once(':').map_or((Ns::None, name), |(prefix, local)| (self.of(prefix), local))
    }

    fn of(&self, prefix: &str) -> Ns {
        self.bound.get(prefix).and_then(|bound| bound.last()).copied().unwrap_or(Ns::None)
    }

    /// The value of the attribute `wanted` among `attrs`, as it is written.
    pub(super) fn value<'p>(&self, part: &'p [u8], attrs: &[AttrSpan], wanted: (Ns, &str)) -> Option<&'p str> {
        attrs.iter().find(|attr| self.attribute(text(part, attr.name)) == wanted).map(|attr| text(part, attr.value))
    }
}

/// The text of a span of a part, which the scan found to be UTF-8.
pub(super) fn text(part: &[u8], (start, end): (usize, usize)) -> &str {
    part.get(start..end).and_then(|bytes| std::str::from_utf8(bytes).ok()).unwrap_or_default()
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/paper/scopes/tests.rs"]
mod tests;
