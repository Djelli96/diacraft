/// The budget's door to the work ahead: it ends the work before the bytes set aside go back, and, for a test, holds the memory in flight to what is set aside.
pub(crate) struct Hook(pub Arc<Ahead>);

impl LookaheadHook for Hook {
    fn drain(&self) {
        self.0.drain();
    }

