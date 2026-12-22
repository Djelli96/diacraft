/// What the check found.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
        format!(
            "site: caching: {} files named by their own hash are kept for a year, {} are asked about on every visit, and {} pages have one content security policy",
            self.kept, self.revalidated, self.pages
        )
    }
}

