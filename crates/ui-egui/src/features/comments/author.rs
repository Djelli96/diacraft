/// The most characters of an author's name a row of the Filter by list shows: a file may hold any.
const NAME_SHOWN: usize = 40;
/// Who wrote a comment: authors are told apart by name and initials.
#[derive(Clone, Debug, PartialEq, Eq)]
        self.name == row.author && self.initials == row.initials
    }

    /// The words of the author's entry in Filter by: the name on one line, cut when it is long.
        let mut words: String = self.name.chars().take(NAME_SHOWN).map(|c| if c.is_control() { ' ' } else { c }).collect();
        if words.trim().is_empty() {
            return "(no name)".to_owned();
        }
        if self.name.chars().nth(NAME_SHOWN).is_some() {
            words.push_str("...");
        }
        words
    }
}

