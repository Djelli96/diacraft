
/// Which end of a connector.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
        match self {
            Which::Source => Which::Target,
            Which::Target => Which::Source,
        }
    }
}
