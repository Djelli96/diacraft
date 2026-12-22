        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
