        let mut text = String::new();
        let mut byte_at = Vec::new();
        for run in runs {
            for c in run.text.chars() {
                byte_at.push(text.len());
                text.push(c);
            }
        }
        byte_at.push(text.len());
        OwnedSource { text, byte_at }
    }

