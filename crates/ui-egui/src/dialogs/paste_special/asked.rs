/// What the person asked of the dialog in a frame.
#[derive(Clone, Copy, Default)]
        Asked { ok: self.ok || other.ok, cancel: self.cancel || other.cancel }
    }
