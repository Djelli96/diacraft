/// What the caller's side and the thread share.
#[derive(Default)]
        let waker = self.waker.lock().unwrap_or_else(PoisonError::into_inner).clone();
        if let Some(wake) = waker {
            wake();
        }
    }

        *self.waker.lock().unwrap_or_else(PoisonError::into_inner) = waker;
    }
}

