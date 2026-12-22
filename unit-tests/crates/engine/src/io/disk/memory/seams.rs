
thread_local! {
    /// A test's look at the moment a read's room is given back, in this thread: never set outside a test.
/// Sets how long a read waits for the read that holds the budget, for the whole process (a test that holds a reservation on purpose, in the thread that then reads, sets none).
pub fn set_read_wait(wait: Duration) {
    READ_WAIT_MS.store(u64::try_from(wait.as_millis()).unwrap_or(u64::MAX), Ordering::Relaxed);
}

/// Runs `run` with `probe` called **in this thread at the moment a read's room is given back** (the reservation of a read, or its slice, dropped and the readers that wait for it woken),
/// so that a test can look at what the thread still holds when the next read may begin to load its file: the file's bytes must be gone by then, on every way out, or two files are in
/// memory at once on a loaded machine, and a test can stand for that machine by pausing there. Test support: it is `#[doc(hidden)]`, nothing in the engine sets it,
/// and it works in the calling thread only. A probe that gives back a room of its own is not called again for it.
#[doc(hidden)]
pub fn when_room_given_back<R>(probe: impl FnMut() + 'static, run: impl FnOnce() -> R) -> R {
    struct Reset(Option<Probe>);
    impl Drop for Reset {
        fn drop(&mut self) {
            let before = self.0.take();
            // A thread that is ending has no slot left to put back into.
            let _ = GIVEN_BACK.try_with(|slot| slot.set(before));
        }
    }
    let before = GIVEN_BACK.try_with(|slot| slot.replace(Some(Box::new(probe)))).ok().flatten();
    let _reset = Reset(before);
    run()
}

    let _ = GIVEN_BACK.try_with(|slot| {
        if let Some(mut probe) = slot.take() {
            probe();
            // Put back unless the probe set another meanwhile.
            if let Some(other) = slot.replace(Some(probe)) {
                slot.set(Some(other));
            }
        }
    });
}

