}

impl<'a> Naming<'a> {
    /// What the attribute `attr` of the element `owner`, with the value `value`, reads as when it is a reference to a matched definition (the first of `refs` that asks for that
    /// attribute on that element decides), or none when it is not one.
        let a = CAttr { name: attr, val: Val::Text(value), quiet: false };
        let tokens = resolve_attr(refs, owner, &a, "", &self.classes)?;
        Some(
            tokens
                .iter()
                .map(|t| match t {
                    Tok::Found(class) => marker(*class),
                    Tok::Raw(text) => (*text).to_owned(),
                })
                .collect::<Vec<String>>()
                .join(" "),
        )
    }

    /// The next child of the container, when `parent` is the container.
        let rule = rules.first()?;
        if parent.is(&rule.container) { self.children.pop_front() } else { None }
    }
}

