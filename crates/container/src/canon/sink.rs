        self.count = self.count.saturating_add(1);
        if self.shown.len() < MAX_SHOWN {
            self.shown.push(Difference { part: self.part.clone(), path: path(), found });
        }
    }

        self.part = label(name.unwrap_or_default());
        self.add(found, String::new);
    }
}

