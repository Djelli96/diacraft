
/// The reads' round trips to the compositor, each made on a thread of its own so that the wait for it ends by the deadline: the library has no time limit,
/// and a compositor that stops answering keeps its thread. While one such thread still waits no other is made, and the next call is
/// [`ClipboardError::Busy`]: a compositor that hangs costs one thread, not one for each key press.
#[derive(Clone)]
        if self.waiting.swap(true, Ordering::SeqCst) {
            return Err(ClipboardError::Busy);
        }
        let waiting = Waiting(Arc::clone(&self.waiting));
        let compositor = Arc::clone(&self.compositor);
        let (report, reported) = mpsc::sync_channel(1);
        std::thread::Builder::new()
            .name("diacraft-clipboard-wayland-read".to_owned())
            .spawn(move || {
                let answer = {
                    let _waiting = waiting;
                    call(compositor.as_ref())
                };
                // Nobody listens when the program gave up waiting.
                let _ = report.send(answer);
            })
            .map_err(|why| ClipboardError::Failed(format!("no clipboard thread: {why}")))?;
        reported.recv_timeout(deadline.saturating_duration_since(Instant::now())).map_err(|why| match why {
            mpsc::RecvTimeoutError::Timeout => ClipboardError::Timeout,
            mpsc::RecvTimeoutError::Disconnected => ClipboardError::Failed("the clipboard thread stopped".to_owned()),
        })
    }
}

