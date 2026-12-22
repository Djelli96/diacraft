
/// What an entry is given as: lent for the call, given with its bytes, or shared with the model.
        match self {
            Input::Lent(bytes) => bytes,
            Input::Owned(bytes) => bytes,
            Input::Shared(bytes) => bytes,
        }
    }
}

