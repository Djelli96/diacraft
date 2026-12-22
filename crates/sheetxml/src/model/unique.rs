        let mut count: HashMap<&str, u32> = HashMap::with_capacity(keys.len());
        for k in keys.iter().flatten() {
