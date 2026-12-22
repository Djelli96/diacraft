pub fn with_tamper<R>(tamper: impl FnMut(&mut Document) + 'static, run: impl FnOnce() -> R) -> R {
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            TAMPER.with(|slot| *slot.borrow_mut() = None);
        }
    }
    TAMPER.with(|slot| *slot.borrow_mut() = Some(Box::new(tamper)));
    let _reset = Reset;
    run()
}

