/// Keeps a [`Budget`] current in this thread ([`Budget::enter`]), and puts the one that was current back when it is dropped. It stays in the thread that made it.
#[derive(Debug)]
pub struct Entered {
}

impl Drop for Entered {
    fn drop(&mut self) {
        let before = self.before.take();
        // A thread that is ending has no slot left to put back into.
        let _ = CURRENT.try_with(|current| current.replace(before));
    }
}

