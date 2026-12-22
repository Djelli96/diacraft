/// The data graphics of the drawing, and which shape of the page has which.
#[derive(Default)]
impl Listing {
    /// How many shapes of the page have the data graphic `name`.
        self.hosts.iter().filter(|(_, held)| held.eq_ignore_ascii_case(name)).count()
    }
}

