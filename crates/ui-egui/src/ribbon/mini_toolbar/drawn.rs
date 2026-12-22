
/// The strip as drawn: its rectangle and its controls, in reading order.
}

impl Drawn {
    /// Where `id` stands among the controls, their arrows counted.
        self.controls.iter().position(|c| c.id == id || c.arrow == Some(id))
    }
}

