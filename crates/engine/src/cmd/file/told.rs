/// What a list of stencils in a file told when the file was opened: for the words of the answer and for its `stencils` field.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
    /// Whether the answer of `file.open` says which stencils were opened: for a template always, and for a drawing when its file named them or its masters made more open than
    /// a new session has.
}

impl Told {
    /// The one warning about the list, or `None` when it said nothing that was left: names that were not opened and that never are followed, and a list longer than is looked at.
        let mut said: Vec<String> = self.not_opened.clone();
        if self.ignored > 0 {
            let (n, what) = (self.ignored, self.what);
            said.push(format!(
                "{n} stencil name{} in the {what} {} not opened: a name is opened only when it is the id of a built-in stencil, and is never followed to a file (open a stencil file with stencil.open)",
                if n == 1 { "" } else { "s" },
                if n == 1 { "was" } else { "were" },
            ));
        }
        if self.cut {
            said.push(format!(
                "the list of stencils in the {} names more than DiaCraft looks at: only the first {} names (within the first 4 KiB) were looked at",
                self.what,
                template::MAX_NAMES
            ));
        }
        (!said.is_empty()).then(|| said.join("; "))
    }
}

