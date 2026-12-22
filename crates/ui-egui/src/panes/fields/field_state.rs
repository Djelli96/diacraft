/// The fields being typed in, and the words about the last value that was refused.
#[derive(Default)]
    /// Why the last value was refused.
    pub error: Option<Refusal>,
    /// An Escape ended an edit in this frame: it was the box's, and the drawing's Escape (which clears the selection) stands aside.
    /// The field that takes the keyboard when it is next drawn (a variable list row of the Shape Data window turned into a text box).
    pub(crate) focus_next: Option<String>,
}

impl FieldState {
    /// A new frame: what the last one drew is what can be asked about.
    pub fn next_frame(&mut self) {
        self.last = std::mem::take(&mut self.now);
    }
