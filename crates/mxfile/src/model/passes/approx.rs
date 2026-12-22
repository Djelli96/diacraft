
/// The most distinct stand-in names counted apart; the rest are counted together.
const MAX_APPROX_NAMES: usize = 256;

/// The stand-ins of a read, counted by the name of the shape they stand for.
#[derive(Default)]
    names: HashMap<Box<str>, u64>,
    /// The stand-ins by the library of their names, `mxgraph.<library>` ([`library::library_of`]); a name with none is in `count` only.
    libraries: HashMap<Box<str>, u64>,
}

impl Approx {
    /// Counts one stand-in for `name`, cut to the characters a case holds.
        self.count = self.count.saturating_add(1);
        let cut = name.char_indices().nth(NAME_CHARS).and_then(|(i, _)| name.get(..i)).unwrap_or(name);
        if let Some(n) = self.names.get_mut(cut) {
            *n = n.saturating_add(1);
        } else if self.names.len() < MAX_APPROX_NAMES {
            self.names.insert(Box::from(cut), 1);
        } else {
            self.other = self.other.saturating_add(1);
        }
        if let Some(library) = library::library_of(cut) {
            if let Some(n) = self.libraries.get_mut(library) {
                *n = n.saturating_add(1);
            } else if self.libraries.len() < MAX_APPROX_NAMES {
                self.libraries.insert(Box::from(library), 1);
            }
        }
    }

    /// The `room` libraries with the most stand-ins, most first, then by name: each with its count.
        let mut ranked: Vec<(&str, u64)> = self.libraries.iter().map(|(name, n)| (&**name, *n)).collect();
        ranked.shared_sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
        ranked.into_iter().take(room).map(|(name, n)| (shown(name, NAME_CHARS), n)).collect()
    }

    /// The `room` most frequent names with their counts, most first, then by name: each `name count`, the name escaped and cut.
        let mut ranked: Vec<(&str, u64)> = self.names.iter().map(|(name, n)| (&**name, *n)).collect();
        ranked.shared_sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
        ranked.into_iter().take(room).map(|(name, n)| format!("{} {n}", shown(name, NAME_CHARS))).collect()
    }
}

