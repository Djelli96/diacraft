
/// What a cell says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
        match text {
            "Full" => Some(Self::Full),
            "Partial" => Some(Self::Partial),
            "Not yet" => Some(Self::NotYet),
            "unknown" => Some(Self::Unknown),
            _ => None,
        }
    }
}

