        match self {
            Trust::None => false,
            Trust::All => true,
            Trust::Of(ids) => ids.contains(&set),
        }
    }
}

