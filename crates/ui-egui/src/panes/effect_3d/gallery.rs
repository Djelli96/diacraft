
/// A gallery: its tiles by group, each `(the word the command takes, the name)`.
impl Gallery {
    /// What the button says of the number `n`: the tile's name, the word for none, or **Custom** for a number with no tile.
        let tile = self.groups.iter().flat_map(|(_, tiles)| tiles.iter()).find(|(word, _)| (self.number)(word) == Some(n));
        match tile {
            Some((_, name)) => name,
            None if n == 0 => self.zero,
            None => "Custom",
        }
    }
}

