/// What every [`Hold`] of the process holds, summed.
static PROCESS: Ledger = Ledger::new();

/// that every session of the program is on; a test that shares its process with others makes a budget of its own (`Budget::private`) so that what it holds, and the reads it runs, are
/// its own. The handle is cheap to clone, and a clone is the same budget.
#[derive(Clone, Debug)]

impl Budget {
    /// The budget of the process: the one the running program has, and the default of every session ([`crate::Session::new`]).
    #[must_use]
    pub fn process() -> Budget {
        Budget(Handle::Static(&PROCESS))
    }

    #[must_use]
    pub fn held(&self) -> u64 {
        self.0.held()
    }

    /// How many reads are waiting for the room a read that is running holds ([`Budget::reserve_read_waiting`]).
    #[must_use]
    pub fn waiting_reads(&self) -> u64 {
        self.0.waiting()
    }

    #[must_use]
    pub fn reserved(&self) -> u64 {
        self.0.reserved()
    }

    /// The limits of a read made now on this budget; see [`read_limits`].
    #[must_use]
    pub fn read_limits(&self) -> diacraft_vsdx::Limits {
        limits_beside(self.0.total())
    }

    /// A hold of `bytes` on this budget: its total is `bytes` more until the hold is dropped.
    #[must_use]
    pub fn hold(&self, bytes: u64) -> Hold {
        Hold::on(self.0.clone(), bytes)
    }

    /// [`reserve_read`] on this budget: all that is left of it, without waiting.
    #[must_use]
    pub fn reserve_read(&self) -> Reservation {
        Reservation::waiting(self.0.clone(), diacraft_vsdx::MAX_MEMORY, Duration::ZERO)
    }

    /// [`reserve_read_waiting`] on this budget.
    #[must_use]
    pub fn reserve_read_waiting(&self, wait: Duration) -> Reservation {
        Reservation::waiting(self.0.clone(), diacraft_vsdx::MAX_MEMORY, wait)
    }

    /// [`reserve_read_brief`] on this budget.
    #[must_use]
    pub fn reserve_read_brief(&self) -> Reservation {
        Reservation::brief(self.0.clone(), diacraft_vsdx::MAX_MEMORY)
    }

    /// Makes this budget the **current** one of this thread until the guard is dropped (the one before it comes back then): the free functions of this module, [`Hold::new`] included,
    /// are on the current budget. A session enters its own while a command runs ([`crate::Session::budget`]).
    #[must_use = "the budget is current only while the guard lives"]
    pub fn enter(&self) -> Entered {
        let before = CURRENT.try_with(|current| current.replace(Some(self.clone()))).ok().flatten();
        Entered { before, thread: PhantomData }
    }
}

/// How many reads are waiting for the room a read that is running holds ([`reserve_read_waiting`]).
#[must_use]
pub fn waiting_reads() -> u64 {
    current().waiting_reads()
}

/// The limits of a read made now: the reader's own, with the memory it may use [`diacraft_vsdx::MAX_MEMORY`] less what the process holds and what the reads that are running have reserved.
/// **A read made with these holds nothing while it runs**, so another read that is running at the same moment is given the same room: a read takes a [`reserve_read`] and is given its
/// [`Reservation::limits`].
#[must_use]
pub fn read_limits() -> diacraft_vsdx::Limits {
    current().read_limits()
}

/// The limits of a read made beside `held` bytes: the reader's own, with `max_memory` what is left of the budget (nothing, when `held` is all of it or more).
#[must_use]
    let defaults = diacraft_vsdx::Limits::default();
    diacraft_vsdx::Limits { max_memory: defaults.max_memory.saturating_sub(held), ..defaults }
}

/// Reserves what is left of the budget for a read that is about to parse a file ([`Reservation`]), **without waiting**. Nothing is left when the process holds the budget or more, or when
/// another read has reserved it: the reservation is then of nothing, and the reader refuses the file in words.
#[must_use]
pub fn reserve_read() -> Reservation {
    current().reserve_read()
}

/// [`reserve_read`] that **waits up to `wait` for a read that is running to end** when it holds the room: the read that is made after it (the window's next Open after a Cancel, while the
/// cancelled thread still parses) is then read against what the first leaves, as the real holds say, and is refused in words if the two do not fit together. It takes no part of what is free
/// while a read holds the budget.
#[must_use]
pub fn reserve_read_waiting(wait: Duration) -> Reservation {
    current().reserve_read_waiting(wait)
}

/// [`reserve_read`] for a read that **must not wait** (a stencil, read on the window's own thread): where a read holds the budget and less than a slice is free, it is given a slice
#[must_use]
pub fn reserve_read_brief() -> Reservation {
    current().reserve_read_brief()
}

