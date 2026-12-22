        match *self {
            Pic::Tabler(def) | Pic::Over(def, _) => vec![def],
            Pic::Pair(pair) => vec![pair.first, pair.second],
            Pic::Own(_) => Vec::new(),
        }
    }
}

