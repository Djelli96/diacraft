/// The word a part's `User.DiaCraftPart` row holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
    Enclosure,
    Breaker1,
    Breaker2,
    Filler,
    Symbol1,
    Symbol2,
    Load,
    Directory,
}

impl Word {
    /// The part the marker's text names; `None` for any other text (a plant, a bed, a word of another program).
        Some(match text {
            "enclosure-8" | "enclosure-12" | "enclosure-24" => Word::Enclosure,
            "breaker-1" => Word::Breaker1,
            "breaker-2" => Word::Breaker2,
            "filler" => Word::Filler,
            "symbol-1" => Word::Symbol1,
            "symbol-2" => Word::Symbol2,
            "load" => Word::Load,
            "directory" => Word::Directory,
            _ => return None,
        })
    }

    /// The word as the marker spells it, as `panel.inspect` names a part's kind.
        match self {
            Word::Enclosure => "enclosure",
            Word::Breaker1 => "breaker-1",
            Word::Breaker2 => "breaker-2",
            Word::Filler => "filler",
            Word::Symbol1 => "symbol-1",
            Word::Symbol2 => "symbol-2",
            Word::Load => "load",
            Word::Directory => "directory",
        }
    }

        matches!(self, Word::Breaker1 | Word::Breaker2)
    }

    /// Whether the part takes a space of an enclosure.
        matches!(self, Word::Breaker1 | Word::Breaker2 | Word::Filler)
    }

        matches!(self, Word::Symbol1 | Word::Symbol2)
    }

    /// Whether the part takes two spaces of a column.
