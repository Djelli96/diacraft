    pub el: &'a El,
    pub declared: &'d HashMap<&'d str, &'d str>,
}

impl Props<'_, '_> {
    /// The value of the property, but not the keyword `inherit` and not an empty one.
        let value = self.declared.get(name).copied().or_else(|| self.el.attr(name))?;
        let value = value.trim();
        (!value.is_empty() && value != "inherit").then_some(value)
    }

    /// Whether a style sheet or the `style` attribute declares it, to a value other than `none`.
        self.declared.get(name).is_some_and(|v| !v.trim().eq_ignore_ascii_case("none"))
    }

    /// Whether the value that applies is the keyword `inherit`.
        self.declared.get(name).copied().or_else(|| self.el.attr(name)).is_some_and(|v| v.trim() == "inherit")
    }
}

