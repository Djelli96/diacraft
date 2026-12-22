impl Clone for RowTable {
    fn clone(&self) -> RowTable {
        RowTable(Mutex::new(self.0.lock().unwrap_or_else(PoisonError::into_inner).clone()))
    }
}

