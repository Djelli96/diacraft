
/// The memory this crate may still make: taken before a thing is made, and given back when it is let go.
        self.left = self.left.checked_sub(n).ok_or(NativeError::TooLarge(
            "the file needs more memory to save than is free: the drawing and the other files that are open leave no room for it",
        ))?;
        Ok(())
    }

