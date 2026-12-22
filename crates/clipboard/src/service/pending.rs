}

impl<T> Pending<T> {
    /// The answer, once: `None` while the request waits or runs, and after the answer was given. It makes up no timeout of its own: how a request that runs ends is
    /// not known until it does.
    pub fn poll(&mut self) -> Option<Result<T, ClipboardError>> {
        if self.taken {
            return None;
        }
        let answer = match self.answered.try_recv() {
            Ok(answer) => answer,
            Err(TryRecvError::Empty) => return None,
            // The thread dropped the request without an answer: the client broke while it ran, and was dropped, so nothing of it is claimed later.
            Err(TryRecvError::Disconnected) => Err(ClipboardError::Failed("the clipboard client broke while answering".to_owned())),
        };
        self.taken = true;
        Some(answer)
    }

    /// Gives up a request that has not begun: the client never sees it. One that runs, or has run, goes on.
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
    }
