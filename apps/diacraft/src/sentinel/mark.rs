}

impl Mark {
    /// Removes the file, while it is still locked: a start that gets the lock afterwards finds it gone.
        if let Err(e) = std::fs::remove_file(&self.path) {
            log::warn!("the mark of a start could not be removed, and it will be reported again ({}): {e}", self.path.display());
        }
    }
}

