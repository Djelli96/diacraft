thread_local! {
    static TANGENTS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

