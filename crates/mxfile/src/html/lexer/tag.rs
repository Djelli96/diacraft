
/// Most attributes a tag keeps. A tag with more has the rest read and left out: the attributes this reader looks at (`style`, `face`, `size`, `color`, `href`) come first in any
/// real label.
/// A start tag: its name as written, its first attributes as written, and whether it ended in `/>`.
#[derive(Debug)]
        Tag { name: "", attrs: [("", ""); MAX_ATTRS], count: 0, self_close: false }
    }

        self.name = name;
        self.count = 0;
        self.self_close = false;
    }

        if let Some(slot) = self.attrs.get_mut(self.count) {
            *slot = (name, value);
            self.count += 1;
        }
    }

    /// The value, as written, of the first attribute called `name` (ASCII case does not matter): empty for an attribute with no value.
        self.attrs.get(..self.count)?.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, v)| *v)
    }
}

