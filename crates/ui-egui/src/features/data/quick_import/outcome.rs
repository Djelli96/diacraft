        match self {
            Outcome::Waiting => "waiting",
            Outcome::Done => "done",
            Outcome::Skipped => "skipped",
            Outcome::Failed => "failed",
        }
    }

    /// What the progress box shows beside the phase.
        match self {
            Outcome::Waiting => "...",
            Outcome::Done => "Done",
            Outcome::Skipped => "Skipped",
            Outcome::Failed => "Failed",
        }
    }
}

