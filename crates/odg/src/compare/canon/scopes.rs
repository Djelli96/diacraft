/// The namespace bindings in force as a walk goes down a tree: each prefix (`""` for the default) to the URIs bound to it, the innermost last.
#[derive(Default)]
}

impl Scopes {
    /// Declares what `el` binds that matters (see [`is_told_by`]), and gives the prefixes it pushed, for [`Scopes::leave`].
        let mut pushed = Vec::new();
        for (key, value) in &el.attrs {
            let prefix = if key == "xmlns" { Some("") } else { key.strip_prefix("xmlns:") };
            if let Some(prefix) = prefix
                && (is_told_by(value) || self.bound.contains_key(prefix))
            {
                self.bound.entry(prefix.to_owned()).or_default().push(value.clone());
                pushed.push(prefix.to_owned());
            }
        }
        pushed
    }

    /// Declares every binding of `el`, whatever the namespace (the manifest's walk, which tells a row by the manifest's namespace).
        for (key, value) in &el.attrs {
            let prefix = if key == "xmlns" { Some("") } else { key.strip_prefix("xmlns:") };
            if let Some(prefix) = prefix {
                self.bound.entry(prefix.to_owned()).or_default().push(value.clone());
            }
        }
    }

        for prefix in pushed {
            if let Some(stack) = self.bound.get_mut(&prefix) {
                stack.pop();
            }
        }
    }

    fn uri(&self, prefix: &str) -> &str {
        self.bound.get(prefix).and_then(|stack| stack.last()).map_or("", String::as_str)
    }

    /// The namespace URI (`""` for none) and local name of an element written `name`.
        match name.split_once(':') {
            Some((prefix, local)) => (self.uri(prefix), local),
            None => (self.uri(""), name),
        }
    }

    /// The same for an attribute: one with no prefix is in no namespace.
        match name.split_once(':') {
            Some((prefix, local)) => (self.uri(prefix), local),
            None => ("", name),
        }
    }
}

/// The namespaces the check tells names by (the office, style, drawing and link ones): a binding of a prefix to any other is of no use to it, and is not kept unless it
/// shadows a binding that is, so that a root of 100,000 declarations costs nothing to enter (every declaration was copied into owned strings, twice).
/// A name in another namespace reads as one in none, which no comparison here takes for any of these.
fn is_told_by(uri: &str) -> bool {
    matches!(uri, OFFICE | STYLE | DRAW | XLINK)
