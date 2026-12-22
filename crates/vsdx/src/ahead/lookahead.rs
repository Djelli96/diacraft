
/// The most parts that are in flight at once, for each thread: the read is the one thread that builds the model, and the threads are to keep ahead of it, not to hold trees.
const IN_FLIGHT_PER_THREAD: usize = 2;

/// What the read keeps of the work ahead: the parts it plans to ask for, in order, and what is set aside for each that is asked for.
pub(crate) struct Lookahead<'p> {
}

impl<'p> Lookahead<'p> {
    pub(crate) fn new(ahead: Arc<Ahead>, workers: usize) -> Lookahead<'p> {
        Lookahead {
            ahead,
            plan: VecDeque::new(),
            reserved: HashMap::new(),
            window: workers.saturating_mul(IN_FLIGHT_PER_THREAD).max(1),
            stopped: false,
        }
    }

    /// The work is over (the budget has paid out what was set aside, after the work let go of everything): nothing more is asked for.
        self.stopped = true;
        self.plan.clear();
        self.reserved.clear();
        self.ahead.cancel_queued();
    }
}
