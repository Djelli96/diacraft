
/// The macro project of a package: the relationships to it (their source and `Id`) and the parts that are VBA.
#[derive(Default)]
        self.rows.is_empty() && self.parts.is_empty()
    }

    /// Adds a part once, whatever the case it is named in.
        if self.seen.insert(fold(&part)) {
            self.parts.push(part);
        }
    }
}

