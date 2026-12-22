        match self {
            Self::First => (DRAWING, INFO),
            Self::Second => (OTHER_DRAWING, OTHER_INFO),
        }
    }

        match self {
            Self::First => Self::Second,
            Self::Second => Self::First,
        }
    }

        match self {
            Self::First => b'0',
            Self::Second => b'1',
        }
    }

    /// The pair the byte of an `active` marker names: `0` the first, `1` the second, and any other byte none (a marker is read from disk, so it may hold anything).
        match byte {
            b'0' => Some(Self::First),
            b'1' => Some(Self::Second),
            _ => None,
        }
    }
}

