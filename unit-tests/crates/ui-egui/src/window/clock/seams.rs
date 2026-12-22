    /// A clock that stays where it is until [`Clock::advance`] moves it.
    pub fn manual() -> Clock {
    }

    /// A clock that goes `step` further each time it is read, to see what a slow machine does to the window: the window reads it once a frame, so every
    /// frame takes `step` more of the window's time, and a timer of 150 ms runs out after a few frames **on any machine, every time**. For the tests' hook
    /// (`DIACRAFT_TEST_CLOCK=tick:60`), never for the application.
    pub fn ticking(step: Duration) -> Clock {
    }

    /// Lets `by` pass on a manual clock. The machine's clock goes by itself: this does nothing to it, nor to a ticking one.
    pub fn advance(&self, by: Duration) {
            let mut passed = passed.lock().unwrap_or_else(PoisonError::into_inner);
            *passed = passed.saturating_add(by);
        }
    }

    /// Whether the clock is a test's.
    pub fn is_manual(&self) -> bool {
