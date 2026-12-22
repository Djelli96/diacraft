    /// The box that takes the file.
    Box,
    Running,
    Done,
    /// The file could not be imported.
    Failed,
}

impl Stage {
        match self {
            Stage::Box => "box",
            Stage::Running => "running",
            Stage::Done => "done",
            Stage::Failed => "failed",
        }
    }
}

