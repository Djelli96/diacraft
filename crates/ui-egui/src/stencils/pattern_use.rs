/// What a pattern master patterns: a fill or a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatternUse {
    Fill,
    Line,
}

impl PatternUse {
    /// The word of `stencil.list`'s `pattern`: `fill` or `line`.
        match v.as_str()? {
            "fill" => Some(PatternUse::Fill),
            "line" => Some(PatternUse::Line),
            _ => None,
        }
    }
}
