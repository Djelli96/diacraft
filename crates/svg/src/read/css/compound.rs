
/// One compound selector (`path.a.b#c[x=y]`).
#[derive(Debug, Default)]
        !self.never
            && (!self.root || is_root)
            && self.tag.as_deref().is_none_or(|t| el.local() == t)
            && self.ids.iter().all(|id| el.attr("id") == Some(id.as_str()))
            && (self.classes.is_empty() || el.attr("class").is_some_and(|c| self.classes.iter().all(|k| c.split_ascii_whitespace().any(|x| x == k))))
            && self.attrs.iter().all(|(name, value)| el.attr(name).is_some_and(|x| value.as_deref().is_none_or(|v| x == v)))
    }

    /// What one test of this compound against `el` costs: its parts, each a look through the element's attributes or its classes.
        let parts = self.classes.len() + self.attrs.len() + self.ids.len();
        let looked = 1 + el.attrs.len() / 16 + el.attr("class").map_or(0, str::len) / 64;
        1 + (parts as u64).saturating_mul(looked as u64)
    }
}

