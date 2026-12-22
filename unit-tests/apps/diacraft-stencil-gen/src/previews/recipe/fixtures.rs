impl Step {
    /// The master the step places, if it places one.
        match self {
            Step::Drop { master, .. } | Step::Line { master, .. } => Some(master),
            Step::Link { master, .. } => master.as_deref(),
            _ => None,
        }
    }
}

