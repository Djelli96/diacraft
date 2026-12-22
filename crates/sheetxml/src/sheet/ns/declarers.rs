        match self {
            Declarers::One(only) => only.id == id,
            Declarers::Many(list) => {
        match self {
            Declarers::One(only) => Box::new(std::iter::once(only)),
            Declarers::Many(list) => Box::new(list.iter().rev()),
        }
    }
}

