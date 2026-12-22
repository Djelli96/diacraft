        let (Some(&a), Some(&b)) = (self.start.get(l), self.start.get(l + 1)) else { return &[] };
        self.lay.get(a..b).unwrap_or_default()
    }
}

