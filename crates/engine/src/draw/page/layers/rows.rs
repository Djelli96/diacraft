    match row.key {
        RowKey::Ix(ix) => Some(ix),
        RowKey::Name(_) => None,
    }
}

