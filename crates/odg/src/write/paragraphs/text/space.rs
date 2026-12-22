
/// What a white space element of a paragraph is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
    /// `text:s` of this many spaces, clamped as the reader clamps it.
    Spaces(usize),
    Tab,
    LineBreak,
}

impl Space {
    /// How many characters it stands for.
        match self {
            Space::Spaces(n) => out.extend(std::iter::repeat_n(' ', n)),
            Space::Tab => out.push('\t'),
            Space::LineBreak => out.push('\u{2028}'),
        }
    }
}
