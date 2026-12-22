        loop {
            let candidate = format!("DiaCraft_20_list_20_{}", self.next);
            self.next = self.next.saturating_add(1);
            if self.taken.insert(candidate.clone()) {
                return candidate;
            }
        }
    }
}

