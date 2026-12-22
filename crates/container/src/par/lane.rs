pub struct Lane<'scope, 'env, T> {
    shared: Arc<Shared<'scope, T>>,
    /// The scope the workers are started in, or none for a lane that runs its tasks where they are given.
    scope: Option<&'scope Scope<'scope, 'env>>,
    max_workers: usize,
    starter: Starter,
}

impl<'scope, T: Send + 'scope> Lane<'scope, '_, T> {
    /// Gives a task, which holds `charge` bytes while it is pending. It runs on a worker, started if the tasks waiting are more than the workers free to take them and the count
    /// allows, or on this thread when no worker can be had.
    pub fn submit(&self, charge: usize, task: impl FnOnce() -> T + Send + 'scope) {
        let mut state = self.shared.lock();
        let number = state.given;
        state.given += 1;
        state.charges.push_back(charge);
        state.charged = state.charged.saturating_add(charge);
        state.queue.push_back((number, Box::new(task)));
        if let Some(scope) = self.scope
            && state.workers.wants_one(state.queue.len(), self.max_workers)
            && !state.no_more_threads
        {
            let shared = Arc::clone(&self.shared);
            let starter = self.starter.clone();
            let place = state.workers.started;
            match Builder::new().name("diacraft-lane".to_owned()).spawn_scoped(scope, move || {
                starter.start(place);
                work(&shared);
            }) {
                // Free until it takes a task, which it looks for when it starts: a task given before then is its to take, and needs no other worker.
                Ok(_) => state.workers.started_one(),
                Err(_) => state.no_more_threads = true,
            }
        }
        if state.workers.started == 0 {
            // No worker, and none can be had: the task runs here, now (the first in the queue, which this task is, being alone in it).
            if let Some((number, task)) = state.queue.pop_front() {
                drop(state);
                let result = run(task);
                self.shared.lock().done.insert(number, result);
            }
            return;
        }
        drop(state);
        self.shared.work.notify_one();
    }

    /// Gives a result that is made already, to be taken in its place in the order (a task that is no work, or work the caller has done itself).
    pub fn submit_done(&self, charge: usize, result: T) {
        let mut state = self.shared.lock();
        let number = state.given;
        state.given += 1;
        state.charges.push_back(charge);
        state.charged = state.charged.saturating_add(charge);
        state.done.insert(number, Ok(result));
    }

    /// How many tasks were given and not taken.
    pub fn pending(&self) -> usize {
        let state = self.shared.lock();
        usize::try_from(state.given - state.taken).unwrap_or(usize::MAX)
    }

    /// The sum of the charges of the tasks given and not taken.
    pub fn charged(&self) -> usize {
        self.shared.lock().charged
    }

    /// The result of the oldest task not taken **when it is made**, and `None` when it is not or when every task given has been taken (it never waits).
    pub fn try_take(&self) -> Option<Result<T, Failed>> {
        let mut state = self.shared.lock();
        let number = state.taken;
        let result = state.done.remove(&number)?;
        state.taken += 1;
        let charge = state.charges.pop_front().unwrap_or(0);
        state.charged = state.charged.saturating_sub(charge);
        Some(result)
    }

    /// The result of the oldest task not taken, waiting for it: `None` when every task given has been taken. The charge of the task is given back.
    pub fn take(&self) -> Option<Result<T, Failed>> {
        let mut state = self.shared.lock();
        if state.taken == state.given {
            return None;
        }
        loop {
            let number = state.taken;
            if let Some(result) = state.done.remove(&number) {
                state.taken += 1;
                let charge = state.charges.pop_front().unwrap_or(0);
                state.charged = state.charged.saturating_sub(charge);
                return Some(result);
            }
            state = self.shared.ready.wait(state).unwrap_or_else(PoisonError::into_inner);
        }
    }
}

where
    T: Send + 'env,
{
    let workers = if cfg!(target_arch = "wasm32") { 0 } else { workers.min(MAX_THREADS) };
    if workers == 0 {
        return body(&Lane { shared: Arc::new(Shared::new()), scope: None, max_workers: 0, starter });
    }
    std::thread::scope(|scope| {
        let lane = Lane { shared: Arc::new(Shared::new()), scope: Some(scope), max_workers: workers, starter };
        // Whatever ends `body` (it returns, or it unwinds), the workers are told to go, so that the scope can join them.
        let _closer = Closer(Arc::clone(&lane.shared));
        body(&lane)
    })
}

