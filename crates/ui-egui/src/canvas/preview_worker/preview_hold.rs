pub struct PreviewHold {
    closed: Mutex<bool>,
    opened: Condvar,
}

impl PreviewHold {
        let mut closed = self.closed.lock().unwrap_or_else(PoisonError::into_inner);
        while *closed {
            closed = self.opened.wait(closed).unwrap_or_else(PoisonError::into_inner);
        }
    }
}

