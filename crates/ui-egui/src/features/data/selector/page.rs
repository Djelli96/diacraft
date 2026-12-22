        match self {
            Page::Source => "source",
            Page::File => "file",
            Page::Table => "table",
            Page::Choose => "choose",
            Page::Key => "key",
        }
    }

        match self {
            Page::Source => None,
            Page::File => Some(Page::Source),
            Page::Table => Some(Page::File),
            Page::Choose => Some(Page::Table),
            Page::Key => Some(Page::Choose),
        }
    }
}
