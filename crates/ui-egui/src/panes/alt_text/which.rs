/// One of the two texts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Which {
    Title,
    Description,
}

impl Which {
    /// The word the engine's commands and the words of the section use.
    pub(crate) const fn word(self) -> &'static str {
        match self {
            Which::Title => "title",
            Which::Description => "description",
        }
    }

    /// The `User` row that holds the text.
        match self {
            Which::Title => diacraft_engine::doc::alt_text::TITLE_ROW,
            Which::Description => diacraft_engine::doc::alt_text::DESCRIPTION_ROW,
        }
    }

        match self {
            Which::Title => TITLE_FIELD,
            Which::Description => DESCRIPTION_FIELD,
        }
    }

        match self {
            Which::Title => &read.title,
            Which::Description => &read.description,
        }
    }

        match self {
            Which::Title => text.title.text,
            Which::Description => text.description.text,
        }
    }
}
