}

impl Drop for Pick {
    fn drop(&mut self) {
        // A chooser that answered before the refresh was dropped (the drawing changed) has put a file in memory that nobody takes.
        if let Ok(Some(path)) = self.rx.try_recv() {
            self.host.release(&path);
        }
    }
}

