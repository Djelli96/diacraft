
/// The path is broken: it is drawn as its frame.
#[derive(Debug)]
    Malformed,
    Error(OdgError),
}

impl From<OdgError> for PathFault {
    fn from(e: OdgError) -> PathFault {
        PathFault::Error(e)
    }
}

