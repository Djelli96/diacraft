    state: Mutex<State<'scope, T>>,
    /// Workers wait here for a task.
        // A worker never holds the lock while a task runs, so a poisoned lock is one whose holder was stopped between two plain assignments: the state is whole.
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

        Shared {
            state: Mutex::new(State {
                queue: VecDeque::new(),
                done: BTreeMap::new(),
                charges: VecDeque::new(),
                given: 0,
                taken: 0,
                charged: 0,
                workers: Workers::default(),
                no_more_threads: false,
                closing: false,
            }),
            work: Condvar::new(),
            ready: Condvar::new(),
        }
    }
}
