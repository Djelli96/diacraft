        match self {
            Declarers::One(_) => 1,
            Declarers::Many(list) => list.len(),
        }
    }
