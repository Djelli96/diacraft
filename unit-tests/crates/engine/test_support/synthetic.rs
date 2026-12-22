thread_local! {
    static INSTALLED: Cell<Option<&'static Catalogue>> = const { Cell::new(None) };
}

