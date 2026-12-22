    }

    /// How long since the clock began.
    pub fn now(&self) -> Duration {
}

impl Default for Clock {
    fn default() -> Clock {
        Clock::real()
    }
}

