        match self {
            Agree::One(v) => Some(text(v)),
            Agree::Mixed => None,
        }
    }
}

